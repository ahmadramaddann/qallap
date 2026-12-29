// The "How to use" and "About" pages.
import Adw from 'gi://Adw';
import GLib from 'gi://GLib';
import Gtk from 'gi://Gtk';

import {load, save} from './prefs-files.js';
import {picture} from './prefs-picture.js';
import {button, line, tryGroup} from './prefs-widgets.js';

const FEATURES = [
    ['fixWord', 'tryFixWord'],
    ['selection', 'trySelection'],
    ['shortcutsFeature', 'tryShortcuts'],
    ['pause', 'tryPause'],
];

export function howToPage({words, arabic}) {
    const {say, lines} = words;
    const page = new Adw.PreferencesPage({
        name: 'how-to', title: say('howTo'), icon_name: 'help-about-symbolic',
    });
    const stack = new Gtk.Stack();
    for (const [feature] of FEATURES) {
        const box = new Gtk.Box({orientation: Gtk.Orientation.VERTICAL, spacing: 12});
        box.append(picture(feature, arabic));
        for (const text of lines(feature))
            box.append(line(text));
        stack.add_titled(box, feature, say(feature));
    }
    const group = new Adw.PreferencesGroup();
    group.add(new Gtk.StackSwitcher({stack, halign: Gtk.Align.CENTER, margin_bottom: 18}));
    group.add(stack);
    page.add(group);

    const trial = tryGroup(say);
    const name = () => {
        const feature = stack.visible_child_name;
        trial.box.title = say(FEATURES.find(f => f[0] === feature)[1]);
        trial.box.text = '';
    };
    stack.connect('notify::visible-child-name', name);
    name();
    page.add(trial.group);
    return {page, group};
}

/** app: {window, logic, words, version, url} */
export function aboutPage(app) {
    const {say} = app.words;
    const page = new Adw.PreferencesPage({
        name: 'about', title: say('about'), icon_name: 'dialog-information-symbolic',
    });

    const general = new Adw.PreferencesGroup({title: say('general')});
    const start = new Adw.SwitchRow({title: say('startWithComputer'), subtitle: say('startNote')});
    const settings = load('settings.ini');
    start.sensitive = settings !== null;
    start.active = !app.logic.settings(settings ?? '').startPaused;
    let undoing = false;
    start.connect('notify::active', () => {
        if (undoing)
            return;
        const text = load('settings.ini');
        const saved = text !== null &&
            save('settings.ini', app.logic.set('start-paused', start.active ? 'no' : 'yes', text));
        if (saved)
            return;
        app.window.add_toast(new Adw.Toast({
            title: say(text === null ? 'settingsUnreadable' : 'notSaved'),
        }));
        undoing = true;
        start.active = !start.active;
        undoing = false;
    });
    general.add(start);
    page.add(general);

    const offers = app.logic.offers('');
    const about = new Adw.PreferencesGroup({
        title: 'قلّاب Qallap',
        description: `${say('version')} ${app.version}`,
    });
    for (const text of say('aboutText').split('\n'))
        about.add(line(text));
    const copy = text => {
        app.window.get_clipboard().set(text);
        app.window.add_toast(new Adw.Toast({title: say('copied')}));
    };
    const contact = new Adw.ActionRow({title: say('contact'), subtitle: offers.mail});
    contact.add_suffix(button(say('copy'), () => copy(offers.mail)));
    // A heart and a speech bubble on either side of the words.
    const words = new Gtk.Box({spacing: 10});
    words.append(new Gtk.Label({label: '♥'}));
    words.append(new Gtk.Label({label: say('share')}));
    words.append(new Gtk.Image({icon_name: 'chat-message-new-symbolic'}));
    const share = new Gtk.Button({child: words, halign: Gtk.Align.CENTER, margin_top: 12});
    share.add_css_class('qallap-share');
    share.update_property([Gtk.AccessibleProperty.LABEL], [say('share')]);
    share.connect('clicked', () => copy(app.arabic ? offers.share.ar : offers.share.en));
    const links = new Gtk.Box({orientation: Gtk.Orientation.VERTICAL, margin_top: 6});
    for (const [name, url] of [['project', app.url], ['issues', `${app.url}/issues`]])
        links.append(new Gtk.LinkButton({uri: url, label: say(name), halign: Gtk.Align.CENTER}));
    const rows = new Adw.PreferencesGroup();
    rows.add(contact);
    rows.add(links);
    const sharing = new Adw.PreferencesGroup();
    sharing.add(share);
    page.add(about);
    page.add(rows);
    page.add(sharing);
    return {page, group: general};
}
