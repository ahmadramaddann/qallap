#!/usr/bin/python3
"""Writes crates/wasm/src/tables.rs and linux/extension/layouts.js from this
computer's keyboard data.

    gen_tables.py           write the files
    gen_tables.py --check   exit 1 if they differ from what would be written
"""
import ctypes as C
import json
import pathlib
import re
import subprocess
import sys
import unicodedata

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "crates/wasm/src/tables.rs"
NAMES_OUT = ROOT / "linux/extension/layouts.js"
# Every layout and variant GNOME offers for English and Arabic whose letters are
# where they are in plain `us` or `ara`. The first three keep the numbers 1 to 3.
ENGLISH = (
    "us", "gb",
    "us+euro", "us+intl", "us+alt-intl", "us+altgr-intl", "us+mac", "us+mac-iso",
    "us+haw", "us+hbs", "us+symbolic", "us+olpc2",
    "gb+extd", "gb+intl", "gb+mac", "gb+mac_intl", "gb+gla", "gb+pl",
)
ARABIC = (
    "ara",
    "ara+digits", "ara+azerty", "ara+azerty_digits",
    "eg", "iq", "sy", "ma", "dz+ar",
)
DEAD = "\0"
SHIFT_CAPS = ((0, 0), (1, 0), (0, 1), (1, 1))


class Names(C.Structure):
    _fields_ = [(n, C.c_char_p) for n in ("rules", "model", "layout", "variant", "options")]


xkb = C.CDLL("libxkbcommon.so.0")
for name, result, args in (
    ("xkb_context_new", C.c_void_p, [C.c_int]),
    ("xkb_keymap_new_from_names", C.c_void_p, [C.c_void_p, C.POINTER(Names), C.c_int]),
    ("xkb_keymap_mod_get_index", C.c_uint32, [C.c_void_p, C.c_char_p]),
    ("xkb_state_new", C.c_void_p, [C.c_void_p]),
    ("xkb_state_update_mask", C.c_int, [C.c_void_p] + [C.c_uint32] * 6),
    ("xkb_state_key_get_utf8", C.c_int, [C.c_void_p, C.c_uint32, C.c_char_p, C.c_size_t]),
    ("xkb_state_key_get_syms", C.c_int,
     [C.c_void_p, C.c_uint32, C.POINTER(C.POINTER(C.c_uint32))]),
):
    function = getattr(xkb, name)
    function.restype, function.argtypes = result, args


def typing_scans():
    """The keys `core` treats as typing, read from its source."""
    source = (ROOT / "crates/core/src/keys.rs").read_text()
    body = re.search(r"TYPING_SCANS: &\[u16\] = &\[(.*?)\];", source, re.S).group(1)
    return [int(code, 16) for code in re.findall(r"0x[0-9A-F]+", body)]


def typed(state, scan):
    # Linux key codes equal the scan codes here; xkb adds 8.
    symbols = C.POINTER(C.c_uint32)()
    count = xkb.xkb_state_key_get_syms(state, scan + 8, C.byref(symbols))
    if any(0xFE50 <= symbols[i] <= 0xFE93 for i in range(count)):
        return DEAD
    buffer = C.create_string_buffer(64)
    xkb.xkb_state_key_get_utf8(state, scan + 8, buffer, 64)
    text = buffer.value.decode()
    if any(unicodedata.category(c) == "Cc" for c in text):
        return ""
    # Programs receive the two letters of lam-alef, not the joined form.
    return "".join(unicodedata.normalize("NFKC", c) if "\ufef5" <= c <= "\ufefc" else c
                   for c in text)


def literal(text):
    if text == DEAD:
        return "DEAD"
    # Marks and signs that could hide in the source are written as numbers.
    out = "".join(c if c.isascii() or unicodedata.category(c) == "Lo" else f"\\u{{{ord(c):x}}}"
                  for c in json.dumps(text, ensure_ascii=False)[1:-1])
    return f'"{out}"'


def read_layout(context, scans, layout):
    """What each key types: plain, Shift, Caps Lock, both."""
    name, _, variant = layout.partition("+")
    names = Names(b"evdev", b"pc105", name.encode(), variant.encode(), b"")
    keymap = xkb.xkb_keymap_new_from_names(context, C.byref(names), 0)
    if not keymap:
        sys.exit(f"no keyboard data for {layout}")
    state = xkb.xkb_state_new(keymap)
    shift, lock = (1 << xkb.xkb_keymap_mod_get_index(keymap, m) for m in (b"Shift", b"Lock"))
    rows = []
    for with_shift, with_caps in SHIFT_CAPS:
        xkb.xkb_state_update_mask(state, shift * with_shift, 0, lock * with_caps, 0, 0, 0)
        rows.append(tuple(typed(state, s) for s in scans))
    return tuple(rows)


def numbered():
    """The distinct tables, and the number of each layout's."""
    context = xkb.xkb_context_new(0)
    scans = typing_scans()
    read = {layout: read_layout(context, scans, layout) for layout in ENGLISH + ARABIC}
    tables, numbers = [], {}
    for base, layouts in (("us", ENGLISH), ("ara", ARABIC)):
        letters = [i for i, text in enumerate(read[base][0]) if text.isalpha()]
        for layout in layouts:
            if any(read[layout][0][i] != read[base][0][i] for i in letters):
                sys.exit(f"the letters of {layout} are not where they are in {base}")
    for layout in ("us", "gb", "ara") + ENGLISH + ARABIC:
        if read[layout] not in [table for _, table in tables]:
            tables.append((layout, read[layout]))
        numbers[layout] = [table for _, table in tables].index(read[layout]) + 1
    return tables, numbers


def constant(layout):
    return re.sub(r"\W", "_", layout).upper()


def generate(tables):
    scans = typing_scans()
    lines = [
        "//! What each key types in Ubuntu's layouts.",
        "//! Written by `linux/gen_tables.py`; do not edit.",
        "",
        "use qallap_core::keys::{Stroke, TYPING_SCANS};",
        "use qallap_core::table::KeyTable;",
        "",
        "const DEAD: &str = \"\\0\";",
        "",
        f"type Keys = [&'static str; {len(scans)}];",
        "",
        "/// One layout, in the order of `TYPING_SCANS`: plain, Shift, Caps Lock, both.",
        "type Layout = [Keys; 4];",
        "",
    ]
    for layout, table in tables:
        lines.append(f"static {constant(layout)}: Layout = [")
        for row in table:
            lines.append("[" + ", ".join(literal(text) for text in row) + "],")
        lines += ["];", ""]
    arms = "".join(f"        {n} => &{constant(layout)},\n"
                   for n, (layout, _) in enumerate(tables, 1))
    lines.append("""/// The table of a layout by the number `linux/extension/layouts.js` gives it.
pub fn table(layout: u32) -> Option<KeyTable> {
    let keys = match layout {
""" + arms + """        _ => return None,
    };
    let mut table = KeyTable::new();
    for (row, (shift, caps)) in keys
        .iter()
        .zip([(false, false), (true, false), (false, true), (true, true)])
    {
        for (&scan, &text) in TYPING_SCANS.iter().zip(row) {
            let stroke = Stroke { scan, shift, caps, altgr: false };
            if text == DEAD {
                table.set_dead(stroke);
            } else {
                table.set(stroke, text);
            }
        }
    }
    Some(table)
}""")
    return subprocess.run(["rustfmt", "--edition", "2024"], input="\n".join(lines) + "\n",
                          text=True, capture_output=True, check=True).stdout


def names(numbers):
    def block(constant_name, layouts):
        rows = "".join(f"    '{layout}': {numbers[layout]},\n" for layout in layouts)
        return f"export const {constant_name} = {{\n{rows}}};\n"

    return ("// The layouts Qallap works with, by GNOME's names, and the number core knows\n"
            "// each one's table by. Written by `linux/gen_tables.py`; do not edit.\n\n"
            + block("ENGLISH", ENGLISH) + "\n" + block("ARABIC", ARABIC))


tables, numbers = numbered()
files = {OUT: generate(tables), NAMES_OUT: names(numbers)}
if "--check" in sys.argv:
    for path, text in files.items():
        if path.read_text() != text:
            sys.exit(f"{path.name} is out of date: run linux/gen_tables.py")
else:
    for path, text in files.items():
        path.write_text(text)
