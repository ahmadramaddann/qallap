// The colours of the window's own pieces.
import Gtk from 'gi://Gtk';

const CSS = `
.qallap-field {
    min-height: 48px; border: 2px solid alpha(currentColor, 0.2); border-radius: 12px;
    font-size: 1.5em; font-weight: bold;
}
.qallap-field.marked { background: #2861ec; color: white; }
.qallap-badge {
    min-width: 40px; min-height: 40px; border-radius: 20px; color: white;
    font-size: 1.4em; font-weight: bold;
    background: linear-gradient(135deg, #2861ec, #0aa595);
}
.qallap-key {
    padding: 6px 16px; border: 2px solid alpha(currentColor, 0.35); border-radius: 9px;
    font-weight: bold;
}
.qallap-key.down { background: #2861ec; border-color: #2861ec; color: white; }
button.qallap-share {
    background: linear-gradient(90deg, #2861ec, #0aa595); color: white;
    border-radius: 14px; padding: 10px 26px; font-weight: bold;
}
button.qallap-share:active { filter: brightness(0.85); }
`;

export function loadStyle(window) {
    const provider = new Gtk.CssProvider();
    provider.load_from_string(CSS);
    Gtk.StyleContext.add_provider_for_display(
        window.get_display(), provider, Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION);
}
