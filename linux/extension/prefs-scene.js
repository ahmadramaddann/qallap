// What the picture on a "How to use" tab shows at a given moment. The same
// times as on Windows (crates/win/src/help/scene.rs), with the keys of Ubuntu.

/** How long a key stays down when tapped. */
const TAP = 150;

const PERIODS = {fixWord: 4500, selection: 5000, shortcutsFeature: 4500, pause: 4500};

/** Where in the times below a picture is: it plays one and a half times slower. */
export const slowed = ms => ms * 2 / 3;

const pressed = (ms, from) => ms >= from && ms < from + TAP;
const cap = (label, down) => ({label, down});

/** The frame of `feature` at `ms`: {text, selected, caps, letter, paused}. */
export function frame(feature, arabic, ms, date) {
    ms %= PERIODS[feature];
    const out = {text: '', selected: false, caps: [], letter: 'Q', paused: false};
    if (feature === 'fixWord') {
        out.caps = [cap('Shift', pressed(ms, 1200) || pressed(ms, 1500))];
        const done = ms >= 1800;
        out.text = done ? 'مرحبا' : 'lvpfh';
        out.letter = done ? 'ق' : 'Q';
    } else if (feature === 'selection') {
        out.caps = [
            cap('Ctrl', ms >= 1600 && ms < 2200),
            cap('Shift', pressed(ms, 1650) || pressed(ms, 1950)),
        ];
        const done = ms >= 2400;
        out.text = done ? 'السلام عليكم' : 'hgsghl ugd;l';
        out.selected = !done && ms >= 800;
        out.letter = done ? 'ق' : 'Q';
    } else if (feature === 'shortcutsFeature') {
        // What is typed, key by key.
        out.caps = [
            cap('=', pressed(ms, 500)),
            cap('d', pressed(ms, 900)),
            cap(arabic ? 'مسافة' : 'Space', pressed(ms, 1400)),
        ];
        out.text = ms < 500 ? '' : ms < 900 ? '=' : ms < 1650 ? '=d' : `${date} `;
    } else {
        const tapped = pressed(ms, 1000) || pressed(ms, 2800);
        out.caps = ['Ctrl', 'Shift', 'F12'].map(label => cap(label, tapped));
        out.text = 'lvpfh';
        out.paused = ms >= 1300 && ms < 3100;
    }
    return out;
}

/** The moment shown when nothing may move: the finished one. */
export const STILL = {fixWord: 1800, selection: 2400, shortcutsFeature: 1650, pause: 1300};
