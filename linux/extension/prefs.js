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

export default class QallapPreferences extends ExtensionPreferences {
    fillPreferencesWindow(window) {
        const logic = new Logic(`${this.path}/qallap.wasm`);
        const version = this.metadata['version-name'] ?? '';
        const app = {window, logic, version, url: this.metadata.url, pair: layoutPair()};
        const direction = Gtk.Widget.get_default_direction();
        const pages = [];
        let shortcuts = null;

        const build = () => {
            const chosen = logic.settings(load('settings.ini') ?? '').language;
            app.arabic = chosen === 'ar' ||
                (chosen === 'auto' && GLib.get_language_names()[0].startsWith('ar'));
            app.words = words(app.arabic);
            const wanted = app.arabic ? Gtk.TextDirection.RTL : Gtk.TextDirection.LTR;
            Gtk.Widget.set_default_direction(wanted);
            window.set_direction(wanted);

            const visible = window.visible_page_name;
            const draft = shortcuts?.draft();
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

        window.set_default_size(640, 700);
        build();

        // After installing, and once after each update: how to use it.
        if (load('welcomed') !== version) {
            save('welcomed', version);
            window.visible_page_name = 'how-to';
        }

        let closing = false;
        window.connect('close-request', () => {
            if (closing || !shortcuts.unsaved()) {
                Gtk.Widget.set_default_direction(direction);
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
