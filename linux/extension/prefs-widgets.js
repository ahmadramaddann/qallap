// Small widgets the window's pages share.
import Adw from 'gi://Adw';
import Gtk from 'gi://Gtk';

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
