"""Erzeugt obj.ttf: 1024 unsichtbare Zeichen (U+E100…U+E4FF), jedes genau 1 em breit.
Die App reserviert damit im Fließtext Platz für eingebettete Formeln (Schriftgröße = Breite)."""
import struct, os
N = 1025
def cksum(b):
    b += b"\0" * (-len(b) % 4)
    return sum(struct.unpack(">%dI" % (len(b)//4), b)) & 0xffffffff
t = {}
t[b"head"] = struct.pack(">IIIIHHqqhhhhHHhhh", 0x10000, 0x10000, 0, 0x5F0F3CF5, 0, 1000, 0, 0, 0, 0, 1000, 1000, 0, 8, 2, 0, 0)
t[b"hhea"] = struct.pack(">IhhhHhhhhhhhhhhhH", 0x10000, 500, -500, 0, 1000, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1)
t[b"maxp"] = struct.pack(">IHHHHHHHHHHHHHH", 0x10000, N, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0)
t[b"hmtx"] = struct.pack(">Hh", 1000, 0) + struct.pack(">%dh" % (N-1), *([0]*(N-1)))
t[b"loca"] = struct.pack(">%dH" % (N+1), *([0]*(N+1)))
t[b"glyf"] = b"\0\0\0\0"
sub = struct.pack(">HHIII", 12, 0, 16+12, 0, 1) + struct.pack(">III", 0xE100, 0xE4FF, 1)
t[b"cmap"] = struct.pack(">HHHHI", 0, 1, 3, 10, 12) + sub
t[b"post"] = struct.pack(">IIhhIIIII", 0x30000, 0, 0, 0, 0, 0, 0, 0, 0)
tags = sorted(t); n = len(tags)
out = struct.pack(">IHHHH", 0x10000, n, 128, 3, n*16-128); off = 12 + 16*n; body = b""
for k in tags:
    d = t[k]; out += struct.pack(">4sIII", k, cksum(d), off+len(body), len(d)); body += d + b"\0"*(-len(d) % 4)
open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "obj.ttf"), "wb").write(out+body)
