// The letter in the top bar and its menu.
import Clutter from 'gi://Clutter';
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

function text(name) {
    return TEXT[name][GLib.get_language_names()[0].startsWith('ar') ? 0 : 1];
}

export const Icon = GObject.registerClass(
class QallapIcon extends PanelMenu.Button {
    _init({onPause, onRestart, onOpen, version}) {
        super._init(0.5, 'Qallap');
        this._letter = new St.Label({text: 'Q', y_align: Clutter.ActorAlign.CENTER});
        this.add_child(this._letter);

        this._switch = new PopupMenu.PopupSwitchMenuItem(text('pause'), false);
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

        this._keyboard = this.menu.addSettingsAction(text('keyboard'),
            'gnome-keyboard-panel.desktop');
        this._keyboard.visible = false;

        this._restart = new PopupMenu.PopupMenuItem(text('restart'));
        this._restart.visible = false;
        this._restart.connect('activate', () => onRestart());
        this.menu.addMenuItem(this._restart);

        this.menu.addMenuItem(new PopupMenu.PopupSeparatorMenuItem());
        this.menu.addAction(text('window'), () => onOpen());

        // Here rather than in the window: GNOME cannot be asked to open the
        // window on a chosen page.
        const about = new PopupMenu.PopupSubMenuMenuItem(text('about'));
        for (const line of [`قلّاب Qallap ${version}`, text('licence')])
            about.menu.addMenuItem(new PopupMenu.PopupMenuItem(line, {reactive: false}));
        about.menu.addAction(text('copyMail'),
            () => St.Clipboard.get_default().set_text(St.ClipboardType.CLIPBOARD, MAIL));
        this.menu.addMenuItem(about);
    }

    /** The language being typed; any other layout leaves the letter as it is. */
    showLayout(id) {
        if (Object.hasOwn(ARABIC, id ?? ''))
            this._letter.text = 'ق';
        else if (Object.hasOwn(ENGLISH, id ?? ''))
            this._letter.text = 'Q';
    }

    /** stopped: why Qallap is not running, one of the names above, or null. */
    showState(paused, stopped) {
        this._letter.opacity = paused || stopped ? 100 : 255;
        this._paused = paused;
        this._switch.setToggleState(paused);
        this._switch.visible = !stopped;
        this._status.visible = !!stopped;
        this._status.label.text = stopped ? text(stopped) : '';
        this._keyboard.visible = stopped === 'layouts';
        this._restart.visible = stopped === 'error';
    }
});
