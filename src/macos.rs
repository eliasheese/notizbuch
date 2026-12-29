//! Everything that talks to macOS directly: the menu bar, native context menus, SF Symbols,
//! the pasteboard, PDF in and out, printing, spell checking, text recognition and audio.

use crate::commands::Cmd;
use eframe::egui;
use std::path::Path;

/// One entry of a native menu.
pub enum MItem {
    Item { title: String, cmd: Cmd, key: &'static str, mods: u8, checked: bool },
    Sep,
    Sub(String, Vec<MItem>),
    /// A greyed-out line used as a heading.
    Label(String),
}

pub const CMD: u8 = 1;
pub const SHIFT: u8 = 2;
pub const ALT: u8 = 4;
pub const CTRL: u8 = 8;

pub fn item(title: impl Into<String>, cmd: Cmd) -> MItem {
    MItem::Item { title: title.into(), cmd, key: "", mods: 0, checked: false }
}
pub fn keyed(title: impl Into<String>, cmd: Cmd, key: &'static str, mods: u8) -> MItem {
    MItem::Item { title: title.into(), cmd, key, mods, checked: false }
}

#[cfg(target_os = "macos")]
pub use imp::*;

#[cfg(target_os = "macos")]
mod imp {
    use super::*;
    use objc2::rc::Retained;
    use objc2::runtime::{AnyObject, NSObject, Sel};
    use objc2::{class, declare_class, msg_send, msg_send_id, mutability, sel, ClassType, DeclaredClass};
    use objc2_foundation::{NSPoint, NSRange, NSString};
    use std::ffi::c_void;
    use std::sync::Mutex;

    #[link(name = "Vision", kind = "framework")]
    extern "C" {}
    #[link(name = "AVFoundation", kind = "framework")]
    extern "C" {}
    #[link(name = "PDFKit", kind = "framework")]
    extern "C" {}
    #[link(name = "AppKit", kind = "framework")]
    extern "C" {}
    #[link(name = "WebKit", kind = "framework")]
    extern "C" {}

    type CGFloat = f64;
    /// CGAffineTransform: six doubles, passed like a C struct (an array would not be).
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct CGAffine {
        a: CGFloat,
        b: CGFloat,
        c: CGFloat,
        d: CGFloat,
        tx: CGFloat,
        ty: CGFloat,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct CGRect {
        x: CGFloat,
        y: CGFloat,
        w: CGFloat,
        h: CGFloat,
    }
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGPDFDocumentCreateWithURL(url: *const c_void) -> *const c_void;
        fn CGPDFDocumentRelease(doc: *const c_void);
        fn CGPDFDocumentGetNumberOfPages(doc: *const c_void) -> usize;
        fn CGPDFDocumentGetPage(doc: *const c_void, n: usize) -> *const c_void;
        fn CGPDFPageGetBoxRect(page: *const c_void, the_box: i32) -> CGRect;
        fn CGPDFPageGetRotationAngle(page: *const c_void) -> i32;
        fn CGPDFPageGetDrawingTransform(page: *const c_void, the_box: i32, rect: CGRect, rotate: i32, keep: bool) -> CGAffine;
        fn CGColorSpaceCreateDeviceRGB() -> *const c_void;
        fn CGColorSpaceRelease(cs: *const c_void);
        fn CGBitmapContextCreate(data: *mut u8, w: usize, h: usize, bits: usize, row: usize, cs: *const c_void, info: u32) -> *mut c_void;
        fn CGContextRelease(c: *mut c_void);
        fn CGContextSetRGBFillColor(c: *mut c_void, r: CGFloat, g: CGFloat, b: CGFloat, a: CGFloat);
        fn CGContextFillRect(c: *mut c_void, r: CGRect);
        fn CGContextScaleCTM(c: *mut c_void, x: CGFloat, y: CGFloat);
        fn CGContextConcatCTM(c: *mut c_void, t: CGAffine);
        fn CGContextDrawPDFPage(c: *mut c_void, page: *const c_void);
    }

    static QUEUE: Mutex<Vec<Cmd>> = Mutex::new(Vec::new());
    static TAGS: Mutex<Vec<Cmd>> = Mutex::new(Vec::new());
    static WAKE: Mutex<Option<egui::Context>> = Mutex::new(None);
    static POPUP: Mutex<Option<Vec<MItem>>> = Mutex::new(None);
    static PRINT: Mutex<Option<std::path::PathBuf>> = Mutex::new(None);
    static DOCK: Mutex<Vec<(String, Cmd)>> = Mutex::new(Vec::new());
    static OPENED: Mutex<Vec<String>> = Mutex::new(Vec::new());

    /// Files and `notizbuch://` links that were handed to the app from outside (Finder, Dock, other programs).
    pub fn take_opened() -> Vec<String> {
        std::mem::take(&mut *crate::safety::lock_ok(&OPENED))
    }

    /// Entries of the Dock menu below the fixed ones: (title, command).
    static STATUS: Mutex<usize> = Mutex::new(0);
    static STATUS_RECENT: Mutex<Vec<(String, Cmd)>> = Mutex::new(Vec::new());

    fn status_items() -> Vec<MItem> {
        let front = |t: &str, c: Cmd| MItem::Item { title: t.into(), cmd: Cmd::Front(Box::new(c)), key: "", mods: 0, checked: false };
        let mut items = vec![
            front("Neue Seite", Cmd::NewPage),
            front("Schnelle Notiz", Cmd::QuickNote),
            front("Zwischenablage als Notiz", Cmd::ClipNote),
            front("Tagesnotiz", Cmd::Today),
            MItem::Sep,
            front("Datei einfügen …", Cmd::InsertFile),
            front("Bildschirmfoto einfügen …", Cmd::Screenshot),
            MItem::Item { title: "Tonaufnahme starten/stoppen".into(), cmd: Cmd::Record, key: "", mods: 0, checked: false },
            MItem::Sep,
            front("Suchen", Cmd::Pane(0)),
        ];
        let recent = crate::safety::lock_ok(&STATUS_RECENT).clone();
        if !recent.is_empty() {
            items.push(MItem::Sep);
            items.push(MItem::Label("Zuletzt bearbeitet".into()));
            items.extend(recent.into_iter().map(|(t, c)| MItem::Item { title: t, cmd: Cmd::Front(Box::new(c)), key: "", mods: 0, checked: false }));
        }
        items.push(MItem::Sep);
        items.push(MItem::Item { title: "Notizbuch öffnen".into(), cmd: Cmd::Activate, key: "", mods: 0, checked: false });
        items
    }

    /// The last pages for the menu-bar icon's menu; the menu is rebuilt when they changed.
    pub fn set_status_recent(items: Vec<(String, Cmd)>) {
        let changed = *crate::safety::lock_ok(&STATUS_RECENT) != items;
        if !changed {
            return;
        }
        *crate::safety::lock_ok(&STATUS_RECENT) = items;
        let cur = *crate::safety::lock_ok(&STATUS);
        if cur != 0 {
            unsafe {
                let menu = build(&status_items(), "");
                let item = cur as *mut AnyObject;
                let _: () = msg_send![item, setMenu: &*menu];
            }
        }
    }
    /// Web views over the page: note id → (view, address) and the ones asked for in this frame.
    static WEBS: Mutex<Vec<(u64, usize, String)>> = Mutex::new(Vec::new());
    static WEBS_SEEN: Mutex<Vec<u64>> = Mutex::new(Vec::new());

    /// Shows a web view at `rect` (x, y, width, height in window points, from the top left).
    pub fn web_view(id: u64, url: &str, rect: [f32; 4], nav: u8) {
        use objc2_foundation::{NSPoint, NSRect, NSSize};
        let local = url.starts_with("file://");
        if !(local || url.starts_with("https://") || url.starts_with("http://")) {
            return;
        }
        unsafe {
            let app = shared_app();
            let mut win: *mut AnyObject = msg_send![&app, mainWindow];
            if win.is_null() {
                win = msg_send![&app, keyWindow];
            }
            if win.is_null() {
                return;
            }
            let content: *mut AnyObject = msg_send![win, contentView];
            if content.is_null() {
                return;
            }
            let bounds: NSRect = msg_send![content, bounds];
            let flipped: bool = msg_send![content, isFlipped];
            let y = if flipped { rect[1] as f64 } else { bounds.size.height - rect[1] as f64 - rect[3] as f64 };
            let frame = NSRect::new(NSPoint::new(rect[0] as f64, y), NSSize::new(rect[2].max(10.0) as f64, rect[3].max(10.0) as f64));
            let mut webs = crate::safety::lock_ok(&WEBS);
            let key = format!("{url}\u{1}{nav}");
            let view = match webs.iter().find(|w| w.0 == id && w.2 == key) {
                Some(w) => w.1 as *mut AnyObject,
                None => {
                    // The address changed or the view is new: a fresh one.
                    if let Some(i) = webs.iter().position(|w| w.0 == id) {
                        let old = webs.remove(i).1 as *mut AnyObject;
                        let _: () = msg_send![old, removeFromSuperview];
                        let _: () = msg_send![old, release];
                    }
                    let config: *mut AnyObject = msg_send![class!(WKWebViewConfiguration), new];
                    let alloc: *mut AnyObject = msg_send![class!(WKWebView), alloc];
                    if nav > 0 && !local {
                        // Keeps clicks from leaving: 1 only links of the same site, 2 no link or form at all.
                        let js = format!("(function(p){{function stop(e){{e.preventDefault();e.stopPropagation();}}document.addEventListener('click',function(e){{var a=e.target.closest&&e.target.closest('a[href]');if(!a)return;if(p==2||a.hostname!==location.hostname)stop(e);}},true);document.addEventListener('submit',function(e){{if(p==2)stop(e);}},true);if(p==2)window.open=function(){{return null;}};}})({nav});");
                        let script: *mut AnyObject = msg_send![class!(WKUserScript), alloc];
                        let script: *mut AnyObject = msg_send![script, initWithSource: &*NSString::from_str(&js), injectionTime: 0isize, forMainFrameOnly: false];
                        let ucc: *mut AnyObject = msg_send![config, userContentController];
                        let _: () = msg_send![ucc, addUserScript: script];
                    }
                    let v: *mut AnyObject = msg_send![alloc, initWithFrame: frame, configuration: config];
                    if v.is_null() {
                        return;
                    }
                    let nsurl: *mut AnyObject = msg_send![class!(NSURL), URLWithString: &*NSString::from_str(url)];
                    if !nsurl.is_null() {
                        if local {
                            // A video file of the notebook: the web view plays it with its own controls.
                            // Own page around the video: a bare video document sits off-centre in a small view.
                            let page = std::env::temp_dir().join(format!("notizbuch-video-{id}.html"));
                            let html = format!("<!DOCTYPE html><html><body style=\"margin:0;background:#000;overflow:hidden\"><video src=\"{url}\" controls autoplay playsinline style=\"position:absolute;left:0;top:0;width:100%;height:100%;object-fit:contain\"></video></body></html>");
                            let wrapper: *mut AnyObject = if std::fs::write(&page, html).is_ok() {
                                msg_send![class!(NSURL), fileURLWithPath: &*NSString::from_str(&page.to_string_lossy())]
                            } else {
                                nsurl
                            };
                            let root: *mut AnyObject = msg_send![class!(NSURL), fileURLWithPath: &*NSString::from_str("/")];
                            let _: *mut AnyObject = msg_send![v, loadFileURL: wrapper, allowingReadAccessToURL: root];
                        } else {
                            let req: *mut AnyObject = msg_send![class!(NSURLRequest), requestWithURL: nsurl];
                            let _: *mut AnyObject = msg_send![v, loadRequest: req];
                        }
                    }
                    let _: () = msg_send![content, addSubview: v];
                    webs.push((id, v as usize, key));
                    // Keep at most a few alive.
                    while webs.len() > 6 {
                        let old = webs.remove(0).1 as *mut AnyObject;
                        let _: () = msg_send![old, removeFromSuperview];
                        let _: () = msg_send![old, release];
                    }
                    v
                }
            };
            let _: () = msg_send![view, setFrame: frame];
            let _: () = msg_send![view, setHidden: false];
            crate::safety::lock_ok(&WEBS_SEEN).push(id);
        }
    }

    /// Back (0), forward (1) or reload (2) in the web view of a note.
    pub fn web_do(id: u64, op: u8) {
        let webs = crate::safety::lock_ok(&WEBS);
        if let Some(w) = webs.iter().find(|w| w.0 == id) {
            let v = w.1 as *mut AnyObject;
            unsafe {
                match op {
                    0 => {
                        let _: *mut AnyObject = msg_send![v, goBack];
                    }
                    1 => {
                        let _: *mut AnyObject = msg_send![v, goForward];
                    }
                    _ => {
                        let _: *mut AnyObject = msg_send![v, reload];
                    }
                }
            }
        }
    }

    /// Hides the web views that no note asked for in this frame (scrolled away, other page).
    pub fn web_end_frame() {
        let mut seen = crate::safety::lock_ok(&WEBS_SEEN);
        let webs = crate::safety::lock_ok(&WEBS);
        for (id, v, _) in webs.iter() {
            if !seen.contains(id) {
                unsafe {
                    // A video that scrolled away must not keep playing unseen.
                    let js = NSString::from_str("document.querySelectorAll('video').forEach(function(x){x.pause()})");
                    let _: () = msg_send![*v as *mut AnyObject, evaluateJavaScript: &*js, completionHandler: std::ptr::null::<AnyObject>()];
                    let _: () = msg_send![*v as *mut AnyObject, setHidden: true];
                }
            }
        }
        seen.clear();
    }

    /// Brings the app to the front.
    pub fn activate() {
        unsafe {
            let app = shared_app();
            let _: () = msg_send![&app, activateIgnoringOtherApps: true];
        }
    }

    static AWAKE: Mutex<usize> = Mutex::new(0);

    /// Hält macOS davon ab, das Programm zu drosseln (App Nap), solange der Live-Webserver läuft: sonst bleiben
    /// die Bilder für Browser stehen, sobald das Fenster verdeckt oder minimiert ist. Die Anzeige darf ausgehen.
    pub fn keep_awake(on: bool) {
        let mut cur = crate::safety::lock_ok(&AWAKE);
        unsafe {
            let info: *mut AnyObject = msg_send![class!(NSProcessInfo), processInfo];
            if on && *cur == 0 {
                // NSActivityUserInitiatedAllowingIdleSystemSleep
                let token: *mut AnyObject = msg_send![info, beginActivityWithOptions: 0x00EF_FFFFu64, reason: &*NSString::from_str("Live-Webserver")];
                if !token.is_null() {
                    let _: *mut AnyObject = msg_send![token, retain];
                    *cur = token as usize;
                }
            } else if !on && *cur != 0 {
                let token = *cur as *mut AnyObject;
                let _: () = msg_send![info, endActivity: token];
                let _: () = msg_send![token, release];
                *cur = 0;
            }
        }
    }

    /// Shows or removes the icon in the menu bar with “Neue Notiz” and “Notizbuch öffnen”.
    pub fn set_status_item(on: bool) {
        let mut cur = crate::safety::lock_ok(&STATUS);
        unsafe {
            let bar: *mut AnyObject = msg_send![class!(NSStatusBar), systemStatusBar];
            if on && *cur == 0 {
                let item: *mut AnyObject = msg_send![bar, statusItemWithLength: -1.0f64];
                if item.is_null() {
                    return;
                }
                let _: *mut AnyObject = msg_send![item, retain];
                let button: *mut AnyObject = msg_send![item, button];
                if !button.is_null() {
                    // The app's own icon, small, as the symbol.
                    let app = shared_app();
                    let icon: *mut AnyObject = msg_send![&app, applicationIconImage];
                    let copy: *mut AnyObject = if icon.is_null() { std::ptr::null_mut() } else { msg_send![icon, copy] };
                    if copy.is_null() {
                        let title = NSString::from_str("✎");
                        let _: () = msg_send![button, setTitle: &*title];
                    } else {
                        let size = objc2_foundation::NSSize::new(18.0, 18.0);
                        let _: () = msg_send![copy, setSize: size];
                        let _: () = msg_send![button, setImage: copy];
                    }
                }
                let items = status_items();
                let menu = build(&items, "");
                let _: () = msg_send![item, setMenu: &*menu];
                *cur = item as usize;
            } else if !on && *cur != 0 {
                let item = *cur as *mut AnyObject;
                let _: () = msg_send![bar, removeStatusItem: item];
                let _: () = msg_send![item, release];
                *cur = 0;
            }
        }
    }

    pub fn set_dock_items(items: Vec<(String, Cmd)>) {
        *crate::safety::lock_ok(&DOCK) = items;
    }

    extern "C" fn dock_menu(_this: *mut AnyObject, _cmd: Sel, _app: *mut AnyObject) -> *mut AnyObject {
        let mut items = vec![MItem::Item { title: "Neue Seite".into(), cmd: Cmd::NewPage, key: "", mods: 0, checked: false }];
        let recent = crate::safety::lock_ok(&DOCK).clone();
        if !recent.is_empty() {
            items.push(MItem::Sep);
            items.push(MItem::Label("Zuletzt bearbeitet".into()));
            items.extend(recent.into_iter().map(|(t, c)| MItem::Item { title: t, cmd: c, key: "", mods: 0, checked: false }));
        }
        unsafe { Retained::autorelease_return(build(&items, "")) }
    }

    extern "C" fn open_urls(this: *mut AnyObject, cmd: Sel, app: *mut AnyObject, urls: *mut AnyObject) {
        crate::safety::guard(|| open_urls_inner(this, cmd, app, urls));
    }

    fn open_urls_inner(_this: *mut AnyObject, _cmd: Sel, _app: *mut AnyObject, urls: *mut AnyObject) {
        unsafe {
            if urls.is_null() {
                return;
            }
            let n: usize = msg_send![urls, count];
            for i in 0..n {
                let url: *mut AnyObject = msg_send![urls, objectAtIndex: i];
                let is_file: bool = msg_send![url, isFileURL];
                let s: Option<Retained<NSString>> = if is_file { msg_send_id![url, path] } else { msg_send_id![url, absoluteString] };
                if let Some(s) = s {
                    crate::safety::lock_ok(&OPENED).push(s.to_string());
                }
            }
        }
        if let Some(ctx) = crate::safety::lock_ok(&WAKE).as_ref() {
            ctx.request_repaint();
        }
    }

    /// Adds the Dock menu and the handling of files and links to the application's delegate (the window library
    /// does not know them). Quietly does nothing if there is no delegate or the methods already exist.
    pub fn install_delegate_hooks() {
        unsafe {
            let app = shared_app();
            let delegate: Option<Retained<AnyObject>> = msg_send_id![&app, delegate];
            let Some(delegate) = delegate else { return };
            let cls: *const AnyObject = msg_send![&delegate, class];
            let dock: unsafe extern "C" fn() = std::mem::transmute(dock_menu as extern "C" fn(*mut AnyObject, Sel, *mut AnyObject) -> *mut AnyObject);
            let open: unsafe extern "C" fn() = std::mem::transmute(open_urls as extern "C" fn(*mut AnyObject, Sel, *mut AnyObject, *mut AnyObject));
            objc2::ffi::class_addMethod(cls as *mut _, sel!(applicationDockMenu:).as_ptr() as *mut _, Some(dock), b"@@:@\0".as_ptr() as *const _);
            objc2::ffi::class_addMethod(cls as *mut _, sel!(application:openURLs:).as_ptr() as *mut _, Some(open), b"v@:@@\0".as_ptr() as *const _);
        }
    }

    fn push(c: Cmd) {
        crate::safety::lock_ok(&QUEUE).push(c);
        if let Some(ctx) = crate::safety::lock_ok(&WAKE).as_ref() {
            ctx.request_repaint();
        }
    }

    pub fn take_commands() -> Vec<Cmd> {
        std::mem::take(&mut *crate::safety::lock_ok(&QUEUE))
    }

    declare_class!(
        struct Target;

        unsafe impl ClassType for Target {
            type Super = NSObject;
            type Mutability = mutability::InteriorMutable;
            const NAME: &'static str = "NotizbuchMenuTarget";
        }

        impl DeclaredClass for Target {}

        unsafe impl Target {
            #[method(menuAction:)]
            fn menu_action(&self, sender: &AnyObject) {
                crate::safety::guard(|| self.menu_action_inner(sender));
            }

            #[method(showPopup:)]
            fn show_popup(&self, arg: *const AnyObject) {
                crate::safety::guard(|| self.show_popup_inner(arg));
            }

            #[method(runPrint:)]
            fn run_print(&self, arg: *const AnyObject) {
                crate::safety::guard(|| self.run_print_inner(arg));
            }
        }
    );

    impl Target {
        fn menu_action_inner(&self, sender: &AnyObject) {
                let tag: isize = unsafe { msg_send![sender, tag] };
                let cmd = crate::safety::lock_ok(&TAGS).get(tag as usize).cloned();
                if let Some(c) = cmd {
                    // In a file panel the editing commands belong to the panel, not the page.
                    if let Some(s) = c.native_selector() {
                        if !main_is_key() {
                            unsafe {
                                let app = shared_app();
                                let nil: *const AnyObject = std::ptr::null();
                                let _: bool = msg_send![&app, sendAction: s, to: nil, from: nil];
                            }
                            return;
                        }
                    }
                    push(c);
                }
        }

        fn show_popup_inner(&self, _arg: *const AnyObject) {
                let spec = crate::safety::lock_ok(&POPUP).take();
                if let Some(spec) = spec {
                    unsafe {
                        let menu = build(&spec, "");
                        let loc: NSPoint = msg_send![class!(NSEvent), mouseLocation];
                        let nil: *const AnyObject = std::ptr::null();
                        let _: bool = msg_send![&menu, popUpMenuPositioningItem: nil, atLocation: loc, inView: nil];
                    }
                }
        }

        fn run_print_inner(&self, _arg: *const AnyObject) {
                let path = crate::safety::lock_ok(&PRINT).take();
                if let Some(p) = path {
                    unsafe { print_now(&p) }
                }
        }
    }

    fn target() -> &'static Target {
        static T: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        let p = *T.get_or_init(|| {
            let t: Retained<Target> = unsafe { msg_send_id![Target::alloc(), init] };
            Retained::into_raw(t) as usize
        });
        // SAFETY: the object is retained for the life of the program.
        unsafe { &*(p as *const Target) }
    }

    unsafe fn shared_app() -> Retained<AnyObject> {
        msg_send_id![class!(NSApplication), sharedApplication]
    }

    fn main_is_key() -> bool {
        unsafe {
            let app = shared_app();
            let key: Option<Retained<AnyObject>> = msg_send_id![&app, keyWindow];
            let Some(key) = key else { return true };
            let panel: bool = msg_send![&key, isKindOfClass: class!(NSPanel)];
            !panel
        }
    }

    fn later(selector: Sel) {
        unsafe {
            let nil: *const AnyObject = std::ptr::null();
            let _: () = msg_send![target(), performSelector: selector, withObject: nil, afterDelay: 0.0f64];
        }
    }

    unsafe fn new_menu(title: &str) -> Retained<AnyObject> {
        let m: objc2::rc::Allocated<AnyObject> = msg_send_id![class!(NSMenu), alloc];
        msg_send_id![m, initWithTitle: &*NSString::from_str(title)]
    }

    unsafe fn new_item(title: &str, action: Option<Sel>, key: &str) -> Retained<AnyObject> {
        let m: objc2::rc::Allocated<AnyObject> = msg_send_id![class!(NSMenuItem), alloc];
        let action = action.unwrap_or(sel!(noAction:));
        msg_send_id![m, initWithTitle: &*NSString::from_str(&crate::lang::tr(title)), action: action, keyEquivalent: &*NSString::from_str(key)]
    }

    unsafe fn separator() -> Retained<AnyObject> {
        msg_send_id![class!(NSMenuItem), separatorItem]
    }

    unsafe fn add(menu: &AnyObject, item: &AnyObject) {
        let _: () = msg_send![menu, addItem: item];
    }

    unsafe fn build(items: &[MItem], title: &str) -> Retained<AnyObject> {
        let menu = new_menu(title);
        for it in items {
            match it {
                MItem::Sep => add(&menu, &separator()),
                MItem::Label(t) => {
                    let i = new_item(t, None, "");
                    let _: () = msg_send![&i, setEnabled: false];
                    add(&menu, &i);
                }
                MItem::Sub(t, sub) => {
                    // With no action and no target the menu bar greys a submenu's title out; a harmless
                    // action on our target (its tag matches no command) keeps it enabled.
                    let i = new_item(t, Some(sel!(menuAction:)), "");
                    let _: () = msg_send![&i, setTarget: target()];
                    let _: () = msg_send![&i, setTag: -1isize];
                    let s = build(sub, t);
                    let _: () = msg_send![&i, setSubmenu: &*s];
                    add(&menu, &i);
                }
                MItem::Item { title, cmd, key, mods, checked } => {
                    let tag = {
                        let mut t = crate::safety::lock_ok(&TAGS);
                        match t.iter().position(|c| c == cmd) {
                            Some(i) => i,
                            None => {
                                t.push(cmd.clone());
                                t.len() - 1
                            }
                        }
                    } as isize;
                    let i = new_item(title, Some(sel!(menuAction:)), key);
                    let _: () = msg_send![&i, setTarget: target()];
                    let _: () = msg_send![&i, setTag: tag];
                    let mut mask = 0usize;
                    if mods & CMD != 0 {
                        mask |= 1 << 20;
                    }
                    if mods & SHIFT != 0 {
                        mask |= 1 << 17;
                    }
                    if mods & ALT != 0 {
                        mask |= 1 << 19;
                    }
                    if mods & CTRL != 0 {
                        mask |= 1 << 18;
                    }
                    let _: () = msg_send![&i, setKeyEquivalentModifierMask: mask];
                    if *checked {
                        let _: () = msg_send![&i, setState: 1isize];
                    }
                    add(&menu, &i);
                }
            }
        }
        menu
    }

    /// Shows a native context menu at the pointer, after the current frame.
    pub fn popup(items: Vec<MItem>) {
        *crate::safety::lock_ok(&POPUP) = Some(items);
        later(sel!(showPopup:));
    }

    /// Replaces the menu bar. `menus` are (title, entries); the application menu is added here.
    pub fn draw_popup(_: &egui::Context) {}
    pub fn set_menu_bar(ctx: &egui::Context, app_menu: Vec<MItem>, menus: Vec<(&str, Vec<MItem>)>) {
        *crate::safety::lock_ok(&WAKE) = Some(ctx.clone());
        unsafe {
            let app = shared_app();
            let bar = new_menu("");
            let attach = |title: &str, menu: &AnyObject| {
                let i = new_item(title, None, "");
                let _: () = msg_send![&i, setSubmenu: menu];
                add(&bar, &i);
            };
            let system = |menu: &AnyObject, title: &str, action: Sel, key: &str, mask: usize| {
                let i = new_item(title, Some(action), key);
                if !key.is_empty() {
                    let _: () = msg_send![&i, setKeyEquivalentModifierMask: mask];
                }
                add(menu, &i);
            };

            let am = build(&app_menu, "Notizbuch");
            add(&am, &separator());
            let services = new_item("Dienste", None, "");
            let sm = new_menu("Dienste");
            let _: () = msg_send![&services, setSubmenu: &*sm];
            add(&am, &services);
            let _: () = msg_send![&app, setServicesMenu: &*sm];
            add(&am, &separator());
            system(&am, "Notizbuch ausblenden", sel!(hide:), "h", 1 << 20);
            system(&am, "Andere ausblenden", sel!(hideOtherApplications:), "h", (1 << 20) | (1 << 19));
            system(&am, "Alle einblenden", sel!(unhideAllApplications:), "", 0);
            add(&am, &separator());
            let quit = build(&[keyed("Notizbuch beenden", Cmd::Quit, "q", CMD)], "");
            let q: Retained<AnyObject> = msg_send_id![&quit, itemAtIndex: 0isize];
            let _: () = msg_send![&quit, removeItem: &*q];
            add(&am, &q);
            attach("Notizbuch", &am);

            for (title, entries) in menus {
                let m = build(&entries, title);
                if title == "Fenster" {
                    system(&m, "Im Dock ablegen", sel!(performMiniaturize:), "m", 1 << 20);
                    system(&m, "Zoomen", sel!(performZoom:), "", 0);
                    add(&m, &separator());
                    system(&m, "Alle nach vorne bringen", sel!(arrangeInFront:), "", 0);
                    let _: () = msg_send![&app, setWindowsMenu: &*m];
                }
                if title == "Hilfe" {
                    let _: () = msg_send![&app, setHelpMenu: &*m];
                }
                attach(title, &m);
            }
            let _: () = msg_send![&app, setMainMenu: &*bar];
        }
    }

    pub fn about_panel() {
        unsafe {
            let app = shared_app();
            let nil: *const AnyObject = std::ptr::null();
            let _: () = msg_send![&app, orderFrontStandardAboutPanel: nil];
        }
    }

    /// Die Zeichenauswahl von macOS (wie ⌃⌘Leertaste); die Wahl landet im Textfeld.
    pub fn character_palette() {
        unsafe {
            let app = shared_app();
            let _: () = msg_send![&app, orderFrontCharacterPalette: std::ptr::null::<AnyObject>()];
        }
    }

    pub fn set_app_icon(png: &[u8]) {
        unsafe {
            let data = ns_data(png);
            let img: objc2::rc::Allocated<AnyObject> = msg_send_id![class!(NSImage), alloc];
            let img: Option<Retained<AnyObject>> = msg_send_id![img, initWithData: &*data];
            if let Some(img) = img {
                let app = shared_app();
                let _: () = msg_send![&app, setApplicationIconImage: &*img];
            }
        }
    }

    unsafe fn ns_data(b: &[u8]) -> Retained<AnyObject> {
        let p = b.as_ptr() as *const c_void;
        msg_send_id![class!(NSData), dataWithBytes: p, length: b.len()]
    }

    unsafe fn data_bytes(d: &AnyObject) -> Vec<u8> {
        let p: *const c_void = msg_send![d, bytes];
        let n: usize = msg_send![d, length];
        if p.is_null() {
            return vec![];
        }
        std::slice::from_raw_parts(p as *const u8, n).to_vec()
    }

    unsafe fn png_of_rep(rep: &AnyObject) -> Option<Vec<u8>> {
        let dict: Retained<AnyObject> = msg_send_id![class!(NSDictionary), dictionary];
        let d: Option<Retained<AnyObject>> = msg_send_id![rep, representationUsingType: 4usize, properties: &*dict];
        d.map(|d| data_bytes(&d))
    }

    /// An SF Symbol as a white mask with alpha, `px` points high, at twice the resolution.
    pub fn symbol(name: &str, pt: f64) -> Option<egui::ColorImage> {
        unsafe {
            let img: Option<Retained<AnyObject>> = msg_send_id![class!(NSImage), imageWithSystemSymbolName: &*NSString::from_str(name), accessibilityDescription: &*NSString::from_str(name)];
            let img = img?;
            let cfg: Retained<AnyObject> = msg_send_id![class!(NSImageSymbolConfiguration), configurationWithPointSize: pt * 2.0, weight: 0.0f64];
            let img: Option<Retained<AnyObject>> = msg_send_id![&img, imageWithSymbolConfiguration: &*cfg];
            let img = img?;
            let tiff: Option<Retained<AnyObject>> = msg_send_id![&img, TIFFRepresentation];
            let rep: Option<Retained<AnyObject>> = msg_send_id![class!(NSBitmapImageRep), imageRepWithData: &*tiff?];
            let png = { let rep = rep?; png_of_rep(&rep)? };
            let rgba = crate::io::decode_image(&png).ok()?.to_rgba8();
            let pixels = rgba.pixels().map(|p| egui::Color32::from_white_alpha(p.0[3])).collect();
            Some(egui::ColorImage { size: [rgba.width() as usize, rgba.height() as usize], pixels })
        }
    }

    // ------------------------------------------------------------ pasteboard

    unsafe fn pasteboard() -> Retained<AnyObject> {
        msg_send_id![class!(NSPasteboard), generalPasteboard]
    }

    pub fn clipboard_string() -> Option<String> {
        if crate::web::in_session() {
            return None;
        }
        unsafe {
            let pb = pasteboard();
            let s: Option<Retained<NSString>> = msg_send_id![&pb, stringForType: &*NSString::from_str("public.utf8-plain-text")];
            s.map(|s| s.to_string().replace("\r\n", "\n"))
        }
    }

    /// A picture on the pasteboard (a screenshot, a copied image), as PNG.
    pub fn clipboard_image() -> Option<Vec<u8>> {
        if crate::web::in_session() {
            return None;
        }
        unsafe {
            let pb = pasteboard();
            for kind in ["public.png", "public.tiff"] {
                let d: Option<Retained<AnyObject>> = msg_send_id![&pb, dataForType: &*NSString::from_str(kind)];
                if let Some(d) = d {
                    if kind == "public.png" {
                        return Some(data_bytes(&d));
                    }
                    let rep: Option<Retained<AnyObject>> = msg_send_id![class!(NSBitmapImageRep), imageRepWithData: &*d];
                    return rep.and_then(|r| png_of_rep(&r));
                }
            }
            None
        }
    }

    /// Legt ein PNG (ohne Alphakanal vom Aufrufer) in die Zwischenablage.
    pub fn set_clipboard_png(png: &[u8]) -> bool {
        if crate::web::in_session() {
            return false;
        }
        unsafe {
            let pb = pasteboard();
            let _: isize = msg_send![&pb, clearContents];
            msg_send![&pb, setData: &*ns_data(png), forType: &*NSString::from_str("public.png")]
        }
    }

    /// Formatierter Text (HTML) mit Klartext als Rückfall.
    pub fn set_clipboard_html(html: &str, plain: &str) -> bool {
        if crate::web::in_session() {
            return false;
        }
        unsafe {
            let pb = pasteboard();
            let _: isize = msg_send![&pb, clearContents];
            let a: bool = msg_send![&pb, setData: &*ns_data(html.as_bytes()), forType: &*NSString::from_str("public.html")];
            let b: bool = msg_send![&pb, setString: &*NSString::from_str(plain), forType: &*NSString::from_str("public.utf8-plain-text")];
            a || b
        }
    }

    // ------------------------------------------------------------ PDF

    unsafe fn file_url(path: &Path) -> Retained<AnyObject> {
        msg_send_id![class!(NSURL), fileURLWithPath: &*NSString::from_str(&path.to_string_lossy())]
    }

    /// Renders every page of a PDF (at most `max`) at `scale` times its size in points.
    pub fn pdf_pages(path: &Path, scale: f64, max: usize) -> Vec<(image::RgbaImage, f32, f32)> {
        let mut out = vec![];
        unsafe {
            let url = file_url(path);
            let doc = CGPDFDocumentCreateWithURL(Retained::as_ptr(&url) as *const c_void);
            if doc.is_null() {
                return out;
            }
            let cs = CGColorSpaceCreateDeviceRGB();
            for n in 1..=CGPDFDocumentGetNumberOfPages(doc).min(max) {
                let page = CGPDFDocumentGetPage(doc, n);
                if page.is_null() {
                    continue;
                }
                let mut b = CGPDFPageGetBoxRect(page, 1); // crop box
                if CGPDFPageGetRotationAngle(page).rem_euclid(180) == 90 {
                    std::mem::swap(&mut b.w, &mut b.h);
                }
                let (w, h) = ((b.w * scale).round() as usize, (b.h * scale).round() as usize);
                if w == 0 || h == 0 || w > 6000 || h > 6000 {
                    continue;
                }
                let mut buf = vec![255u8; w * h * 4];
                let c = CGBitmapContextCreate(buf.as_mut_ptr(), w, h, 8, w * 4, cs, 1); // premultiplied last
                if c.is_null() {
                    continue;
                }
                CGContextSetRGBFillColor(c, 1.0, 1.0, 1.0, 1.0);
                CGContextFillRect(c, CGRect { x: 0.0, y: 0.0, w: w as f64, h: h as f64 });
                CGContextScaleCTM(c, scale, scale);
                let t = CGPDFPageGetDrawingTransform(page, 1, CGRect { x: 0.0, y: 0.0, w: b.w, h: b.h }, 0, true);
                CGContextConcatCTM(c, t);
                CGContextDrawPDFPage(c, page);
                CGContextRelease(c);
                if let Some(img) = image::RgbaImage::from_raw(w as u32, h as u32, buf) {
                    out.push((img, b.w as f32, b.h as f32));
                }
            }
            CGColorSpaceRelease(cs);
            CGPDFDocumentRelease(doc);
        }
        out
    }

    unsafe fn pdf_document(path: &Path) -> Option<Retained<AnyObject>> {
        let url = file_url(path);
        let d: objc2::rc::Allocated<AnyObject> = msg_send_id![class!(PDFDocument), alloc];
        msg_send_id![d, initWithURL: &*url]
    }

    /// The text of every page of a PDF, for the search.
    pub fn pdf_text(path: &Path) -> Vec<String> {
        unsafe {
            let Some(doc) = pdf_document(path) else { return vec![] };
            let n: usize = msg_send![&doc, pageCount];
            (0..n)
                .map(|i| {
                    let page: Option<Retained<AnyObject>> = msg_send_id![&doc, pageAtIndex: i];
                    let s: Option<Retained<NSString>> = page.and_then(|p| msg_send_id![&p, string]);
                    s.map(|s| s.to_string()).unwrap_or_default()
                })
                .collect()
        }
    }

    /// A short tap on the trackpad, as when something snaps into place.
    pub fn haptic_align() {
        unsafe {
            let performer: *mut AnyObject = msg_send![class!(NSHapticFeedbackManager), defaultPerformer];
            if !performer.is_null() {
                // Pattern 1: alignment; time 1: now.
                let _: () = msg_send![performer, performFeedbackPattern: 1isize, performanceTime: 1usize];
            }
        }
    }

    /// Opens the print panel for a PDF file.
    pub fn print_pdf(path: &Path) {
        *crate::safety::lock_ok(&PRINT) = Some(path.to_path_buf());
        later(sel!(runPrint:));
    }

    unsafe fn print_now(path: &Path) {
        let Some(doc) = pdf_document(path) else { return };
        let info: Retained<AnyObject> = msg_send_id![class!(NSPrintInfo), sharedPrintInfo];
        let op: Option<Retained<AnyObject>> = msg_send_id![&doc, printOperationForPrintInfo: &*info, scalingMode: 1isize, autoRotate: true];
        if let Some(op) = op {
            let _: bool = msg_send![&op, runOperation];
        }
    }

    // ------------------------------------------------------------ spelling

    /// Misspelled words of `text` as character ranges.
    pub fn spell(text: &str) -> Vec<(usize, usize)> {
        let mut out = vec![];
        if text.trim().is_empty() {
            return out;
        }
        // UTF-16 offsets (AppKit) to character offsets.
        let mut at16 = Vec::with_capacity(text.len() + 1);
        for (i, c) in text.chars().enumerate() {
            for _ in 0..c.len_utf16() {
                at16.push(i);
            }
        }
        at16.push(text.chars().count());
        unsafe {
            let checker: Retained<AnyObject> = msg_send_id![class!(NSSpellChecker), sharedSpellChecker];
            // The system's language, not the guessed one: guessing lets many capitalised typos pass.
            let lang: Retained<NSString> = msg_send_id![&checker, language];
            let s = NSString::from_str(text);
            let chars: Vec<char> = text.chars().collect();
            let mut from = 0isize;
            while out.len() < 60 {
                let r = check(&checker, &s, from, &lang);
                if r.length == 0 || r.location >= at16.len() - 1 || (r.location as isize) < from {
                    break;
                }
                let (a, b) = (at16[r.location], at16[(r.location + r.length).min(at16.len() - 1)]);
                // English words in German notes are fine.
                let word: String = chars[a..b].iter().collect();
                if check(&checker, &NSString::from_str(&word), 0, &NSString::from_str("en")).length != 0 {
                    out.push((a, b));
                }
                from = (r.location + r.length) as isize;
            }
        }
        out
    }

    unsafe fn check(checker: &AnyObject, text: &NSString, from: isize, lang: &NSString) -> NSRange {
        let nil: *mut isize = std::ptr::null_mut();
        msg_send![checker, checkSpellingOfString: text, startingAt: from, language: lang, wrap: false, inSpellDocumentWithTag: 0isize, wordCount: nil]
    }

    pub fn guesses(word: &str) -> Vec<String> {
        unsafe {
            let checker: Retained<AnyObject> = msg_send_id![class!(NSSpellChecker), sharedSpellChecker];
            let s = NSString::from_str(word);
            let range = NSRange { location: 0, length: word.encode_utf16().count() };
            let lang: Retained<NSString> = msg_send_id![&checker, language];
            let arr: Option<Retained<AnyObject>> = msg_send_id![&checker, guessesForWordRange: range, inString: &*s, language: &*lang, inSpellDocumentWithTag: 0isize];
            let Some(arr) = arr else { return vec![] };
            let n: usize = msg_send![&arr, count];
            (0..n.min(6))
                .map(|i| {
                    let g: Retained<NSString> = msg_send_id![&arr, objectAtIndex: i];
                    g.to_string()
                })
                .collect()
        }
    }

    pub fn learn_word(word: &str) {
        unsafe {
            let checker: Retained<AnyObject> = msg_send_id![class!(NSSpellChecker), sharedSpellChecker];
            let _: () = msg_send![&checker, learnWord: &*NSString::from_str(word)];
        }
    }

    // ------------------------------------------------------------ text in pictures

    /// The words in a picture, read by the Vision framework. Slow; call off the main thread.
    pub fn ocr(picture: &[u8]) -> String {
        objc2::rc::autoreleasepool(|_| unsafe {
            let data = ns_data(picture);
            let dict: Retained<AnyObject> = msg_send_id![class!(NSDictionary), dictionary];
            let h: objc2::rc::Allocated<AnyObject> = msg_send_id![class!(VNImageRequestHandler), alloc];
            let handler: Retained<AnyObject> = msg_send_id![h, initWithData: &*data, options: &*dict];
            let request: Retained<AnyObject> = msg_send_id![class!(VNRecognizeTextRequest), new];
            let langs: Retained<AnyObject> = msg_send_id![class!(NSMutableArray), array];
            for l in ["de-DE", "en-US"] {
                let _: () = msg_send![&langs, addObject: &*NSString::from_str(l)];
            }
            let _: () = msg_send![&request, setRecognitionLanguages: &*langs];
            let reqs: Retained<AnyObject> = msg_send_id![class!(NSArray), arrayWithObject: &*request];
            let mut err: *const AnyObject = std::ptr::null();
            let ok: bool = msg_send![&handler, performRequests: &*reqs, error: &mut err as *mut *const AnyObject];
            if !ok {
                return String::new();
            }
            let results: Option<Retained<AnyObject>> = msg_send_id![&request, results];
            let Some(results) = results else { return String::new() };
            let n: usize = msg_send![&results, count];
            let mut lines = vec![];
            for i in 0..n {
                let obs: Retained<AnyObject> = msg_send_id![&results, objectAtIndex: i];
                let top: Retained<AnyObject> = msg_send_id![&obs, topCandidates: 1usize];
                let count: usize = msg_send![&top, count];
                if count > 0 {
                    let cand: Retained<AnyObject> = msg_send_id![&top, objectAtIndex: 0usize];
                    let s: Retained<NSString> = msg_send_id![&cand, string];
                    lines.push(s.to_string());
                }
            }
            lines.join("\n")
        })
    }

    // ------------------------------------------------------------ audio

    static RECORDER: Mutex<Option<usize>> = Mutex::new(None);
    static PLAYER: Mutex<Option<(usize, String)>> = Mutex::new(None);
    static RATE: Mutex<f32> = Mutex::new(1.0);

    /// Position and length in seconds of the file that is playing.
    pub fn play_pos(path: &Path) -> Option<(f64, f64)> {
        let g = crate::safety::lock_ok(&PLAYER);
        let (p, name) = g.as_ref()?;
        if *name != path.to_string_lossy() {
            return None;
        }
        unsafe {
            let pl = *p as *const AnyObject;
            let playing: bool = msg_send![pl, isPlaying];
            if !playing {
                return None;
            }
            let t: f64 = msg_send![pl, currentTime];
            let d: f64 = msg_send![pl, duration];
            Some((t, d))
        }
    }

    pub fn play_seek(t: f64) {
        if let Some((p, _)) = crate::safety::lock_ok(&PLAYER).as_ref() {
            unsafe {
                let _: () = msg_send![*p as *const AnyObject, setCurrentTime: t];
            }
        }
    }

    /// Playback speed, kept for the next recording as well.
    pub fn play_rate(r: f32) {
        *crate::safety::lock_ok(&RATE) = r;
        if let Some((p, _)) = crate::safety::lock_ok(&PLAYER).as_ref() {
            unsafe {
                let _: () = msg_send![*p as *const AnyObject, setRate: r];
            }
        }
    }

    pub fn rate() -> f32 {
        *crate::safety::lock_ok(&RATE)
    }

    pub fn record_start(path: &Path) -> bool {
        unsafe {
            let settings: Retained<AnyObject> = msg_send_id![class!(NSMutableDictionary), dictionary];
            for (k, v) in [("AVFormatIDKey", u32::from_be_bytes(*b"aac ") as f64), ("AVSampleRateKey", 44100.0), ("AVNumberOfChannelsKey", 1.0)] {
                let n: Retained<AnyObject> = if k == "AVSampleRateKey" {
                    msg_send_id![class!(NSNumber), numberWithDouble: v]
                } else {
                    msg_send_id![class!(NSNumber), numberWithUnsignedInt: v as u32]
                };
                let key = NSString::from_str(k);
                let _: () = msg_send![&settings, setObject: &*n, forKey: &*key];
            }
            let url = file_url(path);
            let r: objc2::rc::Allocated<AnyObject> = msg_send_id![class!(AVAudioRecorder), alloc];
            let mut err: *const AnyObject = std::ptr::null();
            let rec: Option<Retained<AnyObject>> = msg_send_id![r, initWithURL: &*url, settings: &*settings, error: &mut err as *mut *const AnyObject];
            let Some(rec) = rec else { return false };
            let ok: bool = msg_send![&rec, record];
            if ok {
                *crate::safety::lock_ok(&RECORDER) = Some(Retained::into_raw(rec) as usize);
            }
            ok
        }
    }

    pub fn record_stop() {
        if let Some(p) = crate::safety::lock_ok(&RECORDER).take() {
            unsafe {
                if let Some(rec) = Retained::from_raw(p as *mut AnyObject) {
                    let _: () = msg_send![&rec, stop];
                }
            }
        }
    }

    /// Starts playing a file, or stops it if it is the one playing.
    pub fn play_toggle(path: &Path) {
        let key = path.to_string_lossy().into_owned();
        let old = crate::safety::lock_ok(&PLAYER).take();
        if let Some((p, name)) = old {
            unsafe {
                if let Some(pl) = Retained::from_raw(p as *mut AnyObject) {
                    let was: bool = msg_send![&pl, isPlaying];
                    let _: () = msg_send![&pl, stop];
                    if was && name == key {
                        return;
                    }
                }
            }
        }
        unsafe {
            let url = file_url(path);
            let a: objc2::rc::Allocated<AnyObject> = msg_send_id![class!(AVAudioPlayer), alloc];
            let mut err: *const AnyObject = std::ptr::null();
            let pl: Option<Retained<AnyObject>> = msg_send_id![a, initWithContentsOfURL: &*url, error: &mut err as *mut *const AnyObject];
            if let Some(pl) = pl {
                let _: () = msg_send![&pl, setEnableRate: true];
                let _: () = msg_send![&pl, setRate: *crate::safety::lock_ok(&RATE)];
                let _: bool = msg_send![&pl, play];
                *crate::safety::lock_ok(&PLAYER) = Some((Retained::into_raw(pl) as usize, key));
            }
        }
    }

    pub fn stop_playing() {
        if let Some((p, _)) = crate::safety::lock_ok(&PLAYER).take() {
            unsafe {
                if let Some(pl) = Retained::from_raw(p as *mut AnyObject) {
                    let _: () = msg_send![&pl, stop];
                }
            }
        }
    }

    pub fn playing(path: &Path) -> bool {
        let g = crate::safety::lock_ok(&PLAYER);
        let Some((p, name)) = g.as_ref() else { return false };
        if *name != path.to_string_lossy() {
            return false;
        }
        unsafe { msg_send![*p as *const AnyObject, isPlaying] }
    }
}

#[cfg(not(target_os = "macos"))]
mod other {
    use super::*;
    thread_local! {
        static POPUP: std::cell::RefCell<Option<(Vec<MItem>, Option<egui::Pos2>)>> = const { std::cell::RefCell::new(None) };
        static PICKED: std::cell::RefCell<Vec<Cmd>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    pub fn take_commands() -> Vec<Cmd> {
        PICKED.with(|p| std::mem::take(&mut *p.borrow_mut()))
    }
    /// Context menu: shown at the pointer by `draw_popup` (no system menus here).
    pub fn popup(items: Vec<MItem>) {
        POPUP.with(|p| *p.borrow_mut() = Some((items, None)));
    }
    pub fn draw_popup(ctx: &egui::Context) {
        let Some((items, pos)) = POPUP.with(|p| p.borrow_mut().take()) else { return };
        let pos = pos.or_else(|| ctx.pointer_latest_pos()).unwrap_or(egui::pos2(100.0, 100.0));
        let mut picked = None;
        let area = egui::Area::new(egui::Id::new("ctx_popup")).order(egui::Order::Foreground).fixed_pos(pos).show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_min_width(180.0);
                ui.style_mut().visuals.widgets.inactive.weak_bg_fill = egui::Color32::TRANSPARENT;
                ui.style_mut().visuals.widgets.inactive.bg_stroke = egui::Stroke::NONE;
                ui.style_mut().spacing.button_padding = egui::vec2(8.0, 3.0);
                crate::panels::menu_items(ui, &items, &mut picked);
            });
        });
        let outside = ctx.input(|i| i.pointer.any_pressed()) && !ctx.input(|i| i.pointer.interact_pos()).map_or(false, |p| area.response.rect.contains(p));
        let esc = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        if let Some(c) = picked {
            PICKED.with(|p| p.borrow_mut().push(c));
            ctx.request_repaint();
        } else if !outside && !esc {
            POPUP.with(|p| *p.borrow_mut() = Some((items, Some(pos))));
        }
    }
    /// Windows und Linux: Notizbuch-Dateien (`.nbbook`), mit denen das Programm gestartet wurde (Doppelklick,
    /// „Öffnen mit“, Kommandozeile). Sie werden einmal geliefert.
    pub fn take_opened() -> Vec<String> {
        static ONCE: std::sync::Once = std::sync::Once::new();
        let mut out = vec![];
        ONCE.call_once(|| {
            out = std::env::args().skip(1).filter(|a| crate::book::is_book(std::path::Path::new(a)) && std::path::Path::new(a).is_file()).collect();
        });
        out
    }
    pub fn set_dock_items(_: Vec<(String, Cmd)>) {}
    pub fn keep_awake(_: bool) {}
    pub fn set_status_item(_: bool) {}
    pub fn set_status_recent(_: Vec<(String, Cmd)>) {}
    pub fn web_view(_: u64, _: &str, _: [f32; 4], _: u8) {}
    pub fn web_do(_: u64, _: u8) {}
    pub fn web_end_frame() {}
    pub fn activate() {}
    pub fn install_delegate_hooks() {}
    pub fn set_menu_bar(_: &egui::Context, _: Vec<MItem>, _: Vec<(&str, Vec<MItem>)>) {}
    pub fn about_panel() {}
    pub fn set_app_icon(_: &[u8]) {}
    pub fn character_palette() {}
    pub fn symbol(_: &str, _: f64) -> Option<egui::ColorImage> {
        None
    }
    pub fn clipboard_string() -> Option<String> {
        if crate::web::in_session() {
            return None;
        }
        arboard::Clipboard::new().ok()?.get_text().ok().filter(|t| !t.is_empty())
    }
    pub fn set_clipboard_png(png: &[u8]) -> bool {
        if crate::web::in_session() {
            return false;
        }
        let Ok(img) = image::load_from_memory(png) else { return false };
        let rgba = img.to_rgba8();
        let data = arboard::ImageData { width: rgba.width() as usize, height: rgba.height() as usize, bytes: std::borrow::Cow::Owned(rgba.into_raw()) };
        arboard::Clipboard::new().and_then(|mut c| c.set_image(data)).is_ok()
    }
    pub fn set_clipboard_html(html: &str, plain: &str) -> bool {
        if crate::web::in_session() {
            return false;
        }
        arboard::Clipboard::new().and_then(|mut c| c.set().html(html, Some(plain))).is_ok()
    }
    /// The picture on the clipboard as PNG bytes.
    pub fn clipboard_image() -> Option<Vec<u8>> {
        if crate::web::in_session() {
            return None;
        }
        let img = arboard::Clipboard::new().ok()?.get_image().ok()?;
        let rgba = image::RgbaImage::from_raw(img.width as u32, img.height as u32, img.bytes.into_owned())?;
        let mut out = std::io::Cursor::new(Vec::new());
        rgba.write_to(&mut out, image::ImageFormat::Png).ok()?;
        Some(out.into_inner())
    }
    pub use crate::linuxsys::{guesses, learn_word, ocr, pdf_pages, pdf_text, play_rate, play_pos, play_seek, play_toggle, playing, print_pdf, rate, record_start, record_stop, spell, stop_playing};
    pub fn haptic_align() {}
}
#[cfg(not(target_os = "macos"))]
pub use other::*;
