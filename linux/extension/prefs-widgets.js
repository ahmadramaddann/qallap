// Small widgets the window's pages share.
import Adw from 'gi://Adw';
import Gtk from 'gi://Gtk';

/**
 * A shortcut as it is typed, with the = on the side its own name starts from:
 * the right for an Arabic name, the left for any other.
 */
export function typed(name) {
    const arabic = /^\P{L}*\p{Script=Arabic}/u.test(name);
    return `${arabic ? '\u200F' : '\u200E'}=${name}`;
}

export function button(label, onClick, style) {
    const widget = new Gtk.Button({label, valign: Gtk.Align.CENTER});
    if (style)
        widget.add_css_class(style);
    widget.connect('clicked', onClick);
    return widget;
}

/** A line of text that wraps and can be read out. */
export function line(text) {
    return new Gtk.Label({label: text, wrap: true, xalign: 0, halign: Gtk.Align.START});
}

/** A group with a box to try things in. */
export function tryGroup(say) {
    const group = new Adw.PreferencesGroup({description: say('tryIt')});
    const box = new Adw.EntryRow({use_markup: false});
    group.add(box);
    return {group, box};
}
