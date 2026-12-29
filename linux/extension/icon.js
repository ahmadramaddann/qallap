// The icon in the top bar and its menu. Its colour says the language typed.
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import GObject from 'gi://GObject';
import St from 'gi://St';

import * as PanelMenu from 'resource:///org/gnome/shell/ui/panelMenu.js';
import * as PopupMenu from 'resource:///org/gnome/shell/ui/popupMenu.js';

import {ARABIC, ENGLISH} from './layouts.js';

// Arabic, then English.
const TEXT = {
    pause: ['إيقاف مؤقت', 'Pause'],
    layouts: [
        'يحتاج قلّاب إلى العربية والإنجليزية (الأمريكية أو البريطانية) بمواضع الحروف المعتادة.',
        'Qallap needs Arabic and English (US or UK) with the usual letter places.',
    ],
    keyboard: ['إعدادات لوحة المفاتيح', 'Keyboard Settings'],
    error: [
        'توقف قلّاب بسبب خطأ.',
        'Qallap stopped after an error.',
    ],
    restart: ['أعد التشغيل', 'Restart'],
    window: ['اختصاراتي والشرح', 'Shortcuts and Help'],
    about: ['حول قلّاب', 'About Qallap'],
    licence: ['برنامج حر برخصة MIT، لا يتصل بأي شبكة', 'Free, MIT licence. Uses no network.'],
    copyMail: ['انسخ بريد التواصل', 'Copy the contact address'],
    unsupported: [
        'هذا الإصدار من GNOME غير مدعوم.',
        'This version of GNOME is not supported.',
    ],
};

const MAIL = 'qallap.app@gmail.com';

/** Blue for Arabic, brick red for English, grey while not running. */
const picture = name => Gio.icon_new_for_string(
    Gio.File.new_for_uri(import.meta.url).get_parent().get_child(`tray-${name}.svg`).get_path());

export const Icon = GObject.registerClass(
class QallapIcon extends PanelMenu.Button {
    _init({onPause, onRestart, onOpen, language, version}) {
        super._init(0.5, 'Qallap');
        this._language = language;
        this._labels = []; // [label, what says its words]
        this._typed = 'en';
        this._image = new St.Icon({gicon: picture('en'), style_class: 'system-status-icon'});
        this.add_child(this._image);

        this._switch = new PopupMenu.PopupSwitchMenuItem('', false);
        this._say(this._switch, 'pause');
        this._paused = false;
        // Also said when showState moves the switch, which asks for nothing.
        this._switch.connect('toggled', (_, state) => {
            if (state !== this._paused)
                onPause();
        });
        this.menu.addMenuItem(this._switch);

        this._status = new PopupMenu.PopupMenuItem('', {reactive: false});
        this._status.visible = false;
        this.menu.addMenuItem(this._status);

        this._keyboard = this.menu.addSettingsAction('', 'gnome-keyboard-panel.desktop');
        this._say(this._keyboard, 'keyboard');
        this._keyboard.visible = false;

        this._restart = new PopupMenu.PopupMenuItem('');
        this._say(this._restart, 'restart');
        this._restart.visible = false;
        this._restart.connect('activate', () => onRestart());
        this.menu.addMenuItem(this._restart);

        this.menu.addMenuItem(new PopupMenu.PopupSeparatorMenuItem());
        this._say(this.menu.addAction('', () => onOpen()), 'window');

        // Here rather than in the window: GNOME cannot be asked to open the
        // window on a chosen page.
        const about = new PopupMenu.PopupSubMenuMenuItem('');
        this._say(about, 'about');
        about.menu.addMenuItem(new PopupMenu.PopupMenuItem(`قلّاب Qallap ${version}`,
            {reactive: false}));
        const licence = new PopupMenu.PopupMenuItem('', {reactive: false});
        this._say(licence, 'licence');
        about.menu.addMenuItem(licence);
        this._say(about.menu.addAction('',
            () => St.Clipboard.get_default().set_text(St.ClipboardType.CLIPBOARD, MAIL)),
        'copyMail');
        this.menu.addMenuItem(about);

        // The language may have been changed in the window since last time.
        this.menu.connect('open-state-changed', (_, open) => {
            if (open)
                this._relabel();
        });
        this._relabel();
    }

    _say(item, name) {
        this._labels.push([item.label, name]);
    }

    _relabel() {
        this._arabic = this._language() === 'ar' ||
            (this._language() !== 'en' && GLib.get_language_names()[0].startsWith('ar'));
        for (const [label, name] of this._labels)
            label.text = this._text(name);
        this._status.label.text = this._stopped ? this._text(this._stopped) : '';
    }

    _text(name) {
        return TEXT[name][this._arabic ? 0 : 1];
    }

    /** The language being typed; any other layout leaves the colour as it is. */
    showLayout(id) {
        if (Object.hasOwn(ARABIC, id ?? ''))
            this._typed = 'ar';
        else if (Object.hasOwn(ENGLISH, id ?? ''))
            this._typed = 'en';
        this._draw();
    }

    _draw() {
        this._image.gicon = picture(this._paused || this._stopped ? 'paused' : this._typed);
    }

    /** stopped: why Qallap is not running, one of the names above, or null. */
    showState(paused, stopped) {
        this._paused = paused;
        this._switch.setToggleState(paused);
        this._switch.visible = !stopped;
        this._status.visible = !!stopped;
        this._stopped = stopped;
        this._draw();
        this._status.label.text = stopped ? this._text(stopped) : '';
        this._keyboard.visible = stopped === 'layouts';
        this._restart.visible = stopped === 'error';
    }
});
