// The window. It runs in a process of its own, so a fault here does not stop
// the desktop.
import Adw from 'gi://Adw';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Gtk from 'gi://Gtk';

import {ExtensionPreferences} from 'resource:///org/gnome/Shell/Extensions/js/extensions/prefs.js';

import {ARABIC, ENGLISH} from './layouts.js';
import {Logic} from './prefs-core.js';
import {load, save} from './prefs-files.js';
import {aboutPage, howToPage} from './prefs-pages.js';
import {ShortcutsPage} from './prefs-shortcuts.js';
import {loadStyle} from './prefs-style.js';
import {words} from './prefs-text.js';
import {button} from './prefs-widgets.js';

/** The numbers of the two layouts in use, as the extension picks them. */
function layoutPair() {
    const sources = new Gio.Settings({schema_id: 'org.gnome.desktop.input-sources'})
        .get_value('sources').deepUnpack();
    const ids = sources.filter(([type]) => type === 'xkb').map(([, id]) => id);
    const english = ids.find(id => Object.hasOwn(ENGLISH, id)) ?? 'us';
    const arabic = ids.find(id => Object.hasOwn(ARABIC, id)) ?? 'ara';
    return [ENGLISH[english], ARABIC[arabic]];
}

// GNOME takes a window for closed as soon as closing is asked for, even if we
// then ask "are you sure", and two seconds later ends this process under it.
// Its service does not while this is set.
const PERSIST = 'SHELL_DBUS_PERSIST';

/** The window still open, if there is one: GNOME may have forgotten it. */
let open = null;

export default class QallapPreferences extends ExtensionPreferences {
    fillPreferencesWindow(window) {
        const logic = new Logic(`${this.path}/qallap.wasm`);
        const version = this.metadata['version-name'] ?? '';
        const app = {window, logic, version, url: this.metadata.url, pair: layoutPair()};
        const earlier = open;
        const direction = earlier?.direction ?? Gtk.Widget.get_default_direction();
        const pages = [];
        let shortcuts = null;
        let closing = false;

        const build = () => {
            const chosen = logic.settings(load('settings.ini') ?? '').language;
            app.arabic = chosen === 'ar' ||
                (chosen === 'auto' && GLib.get_language_names()[0].startsWith('ar'));
            app.words = words(app.arabic);
            const wanted = app.arabic ? Gtk.TextDirection.RTL : Gtk.TextDirection.LTR;
            Gtk.Widget.set_default_direction(wanted);
            window.set_direction(wanted);

            const visible = window.visible_page_name;
            // Across a change of language, or from the window this one replaces.
            const draft = shortcuts?.draft() ?? earlier?.draft();
            for (const page of pages.splice(0))
                window.remove(page);
            window.title = app.arabic ? 'قلّاب' : 'Qallap';
            shortcuts = new ShortcutsPage(app, draft);
            const built = [
                {page: shortcuts.page, group: shortcuts.editGroup},
                howToPage(app),
                aboutPage(app),
            ];
            for (const {page, group} of built) {
                // The button names the language it switches to.
                group.header_suffix = button(app.words.say('otherLanguage'), change, 'flat');
                window.add(page);
                pages.push(page);
            }
            if (draft && visible)
                window.visible_page_name = visible;
        };
        const change = () => {
            const text = load('settings.ini');
            if (text === null ||
                !save('settings.ini', logic.set('language', app.arabic ? 'en' : 'ar', text))) {
                window.add_toast(new Adw.Toast({
                    title: app.words.say(text === null ? 'settingsUnreadable' : 'notSaved'),
                }));
                return;
            }
            // Not from inside the button that is about to go.
            GLib.idle_add(GLib.PRIORITY_DEFAULT, () => {
                build();
                return GLib.SOURCE_REMOVE;
            });
        };

        loadStyle(window);
        window.set_default_size(640, 700);
        build();

        // After installing, and once after each update: how to use it.
        if (load('welcomed') !== version) {
            save('welcomed', version);
            window.visible_page_name = 'how-to';
        }

        const mine = {
            direction,
            draft: () => shortcuts.draft(),
            leave: () => {
                closing = true;
                window.close();
            },
        };
        open = mine;
        GLib.setenv(PERSIST, '1', true);
        // Only once this one is on screen: GNOME still has to show it, and
        // closing the other makes it forget which window that is.
        if (earlier) {
            const shown = window.connect('map', () => {
                window.disconnect(shown);
                GLib.idle_add(GLib.PRIORITY_DEFAULT, () => {
                    earlier.leave();
                    return GLib.SOURCE_REMOVE;
                });
            });
        }

        window.connect('close-request', () => {
            if (closing || !shortcuts.unsaved()) {
                if (open === mine) {
                    open = null;
                    GLib.unsetenv(PERSIST);
                    Gtk.Widget.set_default_direction(direction);
                }
                return false;
            }
            const {say} = app.words;
            const dialog = new Adw.AlertDialog({heading: say('confirmClose')});
            dialog.add_response('back', say('goBack'));
            dialog.add_response('close', say('closeAnyway'));
            dialog.set_response_appearance('close', Adw.ResponseAppearance.DESTRUCTIVE);
            dialog.default_response = 'back';
            dialog.close_response = 'back';
            dialog.connect('response', (_, response) => {
                if (response === 'close') {
                    closing = true;
                    window.close();
                }
            });
            dialog.present(window);
            return true;
        });
    }
}
