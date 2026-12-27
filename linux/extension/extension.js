import GLib from 'gi://GLib';

import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import {getInputSourceManager} from 'resource:///org/gnome/shell/ui/status/keyboard.js';

import {Core} from './core.js';
import {Hook} from './hook.js';
import {Icon} from './icon.js';
import {ARABIC, ENGLISH} from './layouts.js';
import {configFile, lookUp, readFile} from './shortcuts.js';

export default class Qallap extends Extension {
    newCore(a, b) {
        return new Core(`${this.path}/qallap.wasm`, a, b);
    }

    /** The text of one of Qallap's files, or null if there is none. */
    readConfig(name) {
        return readFile(configFile(name));
    }

    enable() {
        // Turning off and on must neither end a pause nor try again after an
        // error.
        this._paused ??= null; // not yet known
        this._stopped ??= null;
        this._hook = null;
        this._pair = '';

        this._icon = new Icon({
            onPause: () => this._hook?.togglePause(),
            onRestart: () => this._restart(),
            onOpen: () => this.openPreferences(),
            language: () => this._core?.settings(this._settingsFile()).language ?? 'auto',
            version: this.metadata['version-name'],
        });
        Main.panel.addToStatusArea(this.uuid, this._icon);
        this._sources = getInputSourceManager();
        this._signals = [
            this._sources.connect('sources-changed', () => this._start()),
            this._sources.connect('current-source-changed', () => this._showLayout()),
        ];
        this._showLayout();
        this._start();
        this._welcome();
    }

    /**
     * Opens the window once after installing, and once after each update: the
     * window notes the version it was shown for.
     */
    _welcome() {
        if (this._welcomed || this.readConfig('welcomed') === this.metadata['version-name'])
            return;
        // Not while GNOME is still starting.
        this._welcomeTimer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 3000, () => {
            this._welcomeTimer = null;
            this._welcomed = true;
            this.openPreferences();
            return GLib.SOURCE_REMOVE;
        });
    }

    disable() {
        if (this._welcomeTimer)
            GLib.source_remove(this._welcomeTimer);
        this._welcomeTimer = null;
        for (const id of this._signals)
            this._sources.disconnect(id);
        this._signals = null;
        this._sources = null;
        this._stop();
        this._icon.destroy();
        this._icon = null;
        // _paused and _stopped are kept: GNOME turns extensions off and on by
        // itself, at the lock screen and when another one is turned off.
    }

    _settingsFile() {
        return this.readConfig('settings.ini') ?? '';
    }

    /** Tries again after an error, when asked to from the menu. */
    _restart() {
        this._stopped = null;
        this._start();
    }

    _showLayout() {
        this._icon.showLayout(this._sources.currentSource?.id);
    }

    _showState() {
        this._icon.showState(!!this._paused, this._stopped);
    }

    /** Runs with the first English and the first Arabic layout the user has. */
    _start() {
        if (this._stopped !== 'error')
            this._startWith(this._findPair());
        this._showState();
    }

    _findPair() {
        const ids = Object.values(this._sources.inputSources)
            .filter(source => source.type === 'xkb').map(source => source.id);
        const english = ids.find(id => Object.hasOwn(ENGLISH, id));
        const arabic = ids.find(id => Object.hasOwn(ARABIC, id));
        return english && arabic ? [english, arabic] : null;
    }

    _startWith(pair) {
        if (pair && pair.join() === this._pair)
            return;
        this._stop();
        this._stopped = pair ? null : 'layouts';
        if (!pair)
            return;
        if (!Hook.supported()) {
            this._stopped = 'unsupported';
            return;
        }
        try {
            const core = this.newCore(...pair);
            // "Start with the computer" unticked in the window: asked once
            // after logging in.
            this._paused ??= core.settings(this._settingsFile()).startPaused;
            this._core = core;
            const hook = new Hook(core, {
                lookUp,
                onPaused: paused => {
                    this._paused = paused;
                    this._showState();
                },
                onError: () => {
                    this._hook = null;
                    this._stopped = 'error';
                    this._showState();
                },
            });
            this._hook = hook;
            hook.enable();
            this._pair = pair.join();
            if (this._paused)
                hook.togglePause();
        } catch (error) {
            console.warn(`Qallap did not start: ${error?.name} at ${error?.lineNumber}`);
            this._stop();
            this._stopped = 'error';
        }
    }

    _stop() {
        this._hook?.disable();
        this._hook = null;
        this._core = null;
        this._pair = '';
    }
}
