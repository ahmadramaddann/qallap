// The small moving picture above a feature's lines.
import GLib from 'gi://GLib';
import Gtk from 'gi://Gtk';

import {frame, slowed, STILL} from './prefs-scene.js';

/** Redrawn this often while on screen. */
const STEP_MS = 50;

export function picture(feature, arabic) {
    const field = new Gtk.Label({hexpand: true});
    const badge = new Gtk.Label({valign: Gtk.Align.CENTER});
    badge.add_css_class('qallap-badge');
    const top = new Gtk.Box({spacing: 12});
    top.append(field);
    top.append(badge);
    // The keys are written left to right in both languages.
    const keys = new Gtk.Box({spacing: 10, halign: Gtk.Align.CENTER});
    keys.set_direction(Gtk.TextDirection.LTR);
    const box = new Gtk.Box({orientation: Gtk.Orientation.VERTICAL, spacing: 10});
    box.append(top);
    box.append(keys);
    // Described by the lines under it.
    box.update_property([Gtk.AccessibleProperty.LABEL], ['']);

    let shown = '';
    const draw = ms => {
        const now = GLib.DateTime.new_now_local();
        const next = frame(feature, arabic, ms, now.format('%d/%m/%Y'));
        const same = JSON.stringify(next);
        if (same === shown)
            return;
        shown = same;
        field.label = next.text;
        field.css_classes = next.selected ? ['qallap-field', 'marked'] : ['qallap-field'];
        badge.label = next.letter;
        badge.opacity = next.paused ? 0.35 : 1;
        for (let key = keys.get_first_child(); key; key = keys.get_first_child())
            keys.remove(key);
        for (const {label, down} of next.caps) {
            const key = new Gtk.Label({label});
            key.css_classes = down ? ['qallap-key', 'down'] : ['qallap-key'];
            keys.append(key);
        }
    };

    let timer = 0;
    const stop = () => {
        if (timer)
            GLib.source_remove(timer);
        timer = 0;
    };
    box.connect('map', () => {
        stop();
        if (!box.get_settings().gtk_enable_animations) {
            draw(STILL[feature]);
            return;
        }
        const started = GLib.get_monotonic_time();
        draw(0);
        timer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, STEP_MS, () => {
            draw(slowed((GLib.get_monotonic_time() - started) / 1000));
            return GLib.SOURCE_CONTINUE;
        });
    });
    box.connect('unmap', stop);
    draw(STILL[feature]);
    return box;
}
