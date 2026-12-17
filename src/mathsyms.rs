//! Further sign names of OneNote's equation editor, from the keyword table of Unicode Technical
//! Note 28 (UnicodeMath), with the spacing given there.

pub const MORE: &[(&str, char)] = &[
    ("Cap", '⋒'), ("Colon", '∷'), ("Cup", '⋓'), ("Dd", 'ⅅ'), ("Deltaeq", '≜'), ("Doteq", '≑'),
    ("Longleftarrow", '⟸'), ("Longleftrightarrow", '⟺'), ("Longrightarrow", '⟹'), ("Subset", '⋐'), ("Supset", '⋑'), ("Updownarrow", '⇕'),
    ("VDash", '⊫'), ("Vdash", '⊩'), ("Vvdash", '⊪'), ("amalg", '∐'), ("angmsd", '∡'), ("angrtvb", '⊾'),
    ("angsph", '∢'), ("aoint", '∳'), ("approxeq", '≊'), ("backsim", '∽'), ("backsimeq", '⋍'), ("beth", 'ℶ'),
    ("between", '≬'), ("bigodot", '⨀'), ("bigsqcap", '⨅'), ("bigsqcup", '⨆'), ("bigudot", '⨀'), ("biguplus", '⨄'),
    ("bowtie", '⋈'), ("boxdot", '⊡'), ("boxminus", '⊟'), ("boxplus", '⊞'), ("boxtimes", '⊠'), ("bumpeq", '≏'),
    ("circeq", '≗'), ("circlearrowleft", '↺'), ("circlearrowright", '↻'), ("clubsuit", '♣'), ("coint", '∲'), ("colon", '∶'),
    ("complement", '∁'), ("curlyeqprec", '⋞'), ("curlyeqsucc", '⋟'), ("curlyvee", '⋎'), ("curlywedge", '⋏'), ("curvearrowleft", '↶'),
    ("curvearrowright", '↷'), ("cwint", '∱'), ("dag", '†'), ("daleth", 'ℸ'), ("dasharrowleft", '⇠'), ("dasharrowright", '⇢'),
    ("dashv", '⊣'), ("dd", 'ⅆ'), ("ddag", '‡'), ("degc", '℃'), ("degf", '℉'), ("diamond", '⋄'),
    ("diamondsuit", '♢'), ("divideontimes", '⋇'), ("dotminus", '∸'), ("dotplus", '∔'), ("downarrows", '⇊'), ("downharpoonleft", '⇃'),
    ("downharpoonright", '⇂'), ("ee", 'ⅇ'), ("epar", '⋕'), ("eqcirc", '≖'), ("eqgtr", '⋝'), ("eqless", '⋜'),
    ("fallingdotseq", '≒'), ("frown", '⌢'), ("geqq", '≧'), ("ggg", '⋙'), ("gimel", 'ℷ'), ("gneqq", '≩'),
    ("gnsim", '⋧'), ("gtrdot", '⋗'), ("gtreqless", '⋛'), ("gtrless", '≷'), ("gtrsim", '≳'), ("heartsuit", '♡'),
    ("hookleftarrow", '↩'), ("ii", 'ⅈ'), ("iiiint", '⨌'), ("inc", '∆'), ("intercal", '⊺'), ("intersection", '∩'),
    ("jj", 'ⅉ'), ("ldsh", '↲'), ("leftarrowtail", '↢'), ("leftharpoondown", '↽'), ("leftharpoonup", '↼'), ("leftleftarrows", '⇇'),
    ("leftrightarrows", '⇆'), ("leftrightharpoons", '⇋'), ("leftrightwavearrow", '↭'), ("leftsquigarrow", '⇜'), ("leftthreetimes", '⋋'), ("leftwavearrow", '↜'),
    ("leqq", '≦'), ("lessdot", '⋖'), ("lesseqgtr", '⋚'), ("lessgtr", '≶'), ("lesssim", '≲'), ("lmoust", '⎰'),
    ("lneqq", '≨'), ("lnsim", '⋦'), ("longleftarrow", '⟵'), ("longleftrightarrow", '⟷'), ("longrightarrow", '⟶'), ("looparrowleft", '↫'),
    ("looparrowright", '↬'), ("lrhar", '⇋'), ("ltimes", '⋉'), ("mapstoleft", '↤'), ("multimap", '⊸'), ("nLeftarrow", '⇍'),
    ("nLeftrightarrow", '⇎'), ("nRightarrow", '⇏'), ("nVdash", '⊭'), ("napprox", '≉'), ("nasymp", '≭'), ("ncong", '≇'),
    ("nequiv", '≢'), ("ngeq", '≱'), ("ngt", '≯'), ("nleftarrow", '↚'), ("nleftrightarrow", '↮'), ("nleq", '≰'),
    ("nless", '≮'), ("notni", '∌'), ("nparallel", '∦'), ("nprec", '⊀'), ("npreccurlyeq", '⋠'), ("nrightarrow", '↛'),
    ("nsim", '≁'), ("nsimeq", '≄'), ("nsqsubseteq", '⋢'), ("nsqsuperseteq", '⋣'), ("nsub", '⊄'), ("nsubseteq", '⊈'),
    ("nsucc", '⊁'), ("nsucccurlyeq", '⋡'), ("nsup", '⊅'), ("nsupseteq", '⊉'), ("ntriangleleft", '⋪'), ("ntrianglelefteq", '⋬'),
    ("ntriangleright", '⋫'), ("ntrianglerighteq", '⋭'), ("nvdash", '⊬'), ("oast", '⊛'), ("ocirc", '⊚'), ("odash", '⊝'),
    ("oeq", '⊜'), ("oiiint", '∰'), ("oiint", '∯'), ("oo", '∞'), ("pitchfork", '⋔'), ("pppprime", '⁗'),
    ("ppprime", '‴'), ("pprime", '″'), ("prcue", '≼'), ("preccurlyeq", '≼'), ("preceq", '⪯'), ("precnsim", '⋨'),
    ("precsim", '≾'), ("qed", '∎'), ("ratio", '∶'), ("rddots", '⋰'), ("rdsh", '↳'), ("rightangle", '∟'),
    ("rightarrowtail", '↣'), ("rightharpoondown", '⇁'), ("rightleftarrows", '⇄'), ("rightrightarrows", '⇉'), ("rightsquigarrow", '⇝'), ("rightthreetimes", '⋌'),
    ("rightwavearrow", '↝'), ("risingdotseq", '≓'), ("rlhar", '⇌'), ("rmoust", '⎱'), ("rtimes", '⋊'), ("spadesuit", '♠'),
    ("sqcap", '⊓'), ("sqcup", '⊔'), ("sqsubset", '⊏'), ("sqsubseteq", '⊑'), ("sqsupset", '⊐'), ("sqsupseteq", '⊒'),
    ("subsetneq", '⊊'), ("subsub", '⫕'), ("subsup", '⫓'), ("succcurlyeq", '≽'), ("succeq", '⪰'), ("succnsim", '⋩'),
    ("succsim", '≿'), ("supsetneq", '⊋'), ("supsub", '⫔'), ("supsup", '⫖'), ("trianglelefteq", '⊴'), ("trianglerighteq", '⊵'),
    ("twoheadleftarrow", '↞'), ("twoheadrightarrow", '↠'), ("union", '∪'), ("updownarrows", '⇅'), ("upharpoonleft", '↿'), ("upharpoonright", '↾'),
    ("uplus", '⊎'), ("upuparrows", '⇈'), ("varkappa", 'ϰ'), ("vartriangleleft", '⊲'), ("vartriangleright", '⊳'), ("wr", '≀'),
];

/// Spaced like `=`.
pub const RELATIONS: &str = "∷≑⟸⟺⟹⋐⋑⊫⊩⊪∡⊾∢≊∽⋍≬⋈≏≗∶⋞⋟⊣⋕≖⋝⋜≒≧⋙≩⋧⋗⋛≷≳≦⋖⋚≶≲⎰≨⋦⟵⟷⟶⊸⊭≉≭≇≢≱≯≰≮∌∦⊀⋠≁≄⋢⋣⊄⊈⊁⋡⊅⊉⋪⋬⋫⋭⊬≼⪯⋨≾⋰≓⎱⊏⊑⊐⊒⊊⫕⫓≽⪰⋩≿⊋⫔⫖⊴⊵⊲⊳≔⋘";
/// Spaced like `+`.
pub const BINARY: &str = "⋒⋓⊡⊟⊞⊠⋎⋏⋄⋇∸∔⊺⋋⋉⊛⊚⊝⊜⋔⋌⋊⊓⊔⊎≀";
