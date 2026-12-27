// core's WebAssembly as the window uses it: see crates/wasm/src/window.rs.
import GLib from 'gi://GLib';

export class Logic {
    constructor(path) {
        const [, bytes] = GLib.file_get_contents(path);
        const module = new WebAssembly.Module(bytes);
        this._wasm = new WebAssembly.Instance(module, {}).exports;
        this._decoder = new TextDecoder();
        this._encoder = new TextEncoder();
    }

    /** The shortcuts in `file`, each with what it gives now. */
    rows(file) {
        const now = GLib.DateTime.new_now_local();
        this._give(file);
        return this._said(this._wasm.qallap_rows(now.get_year(), now.get_month(),
            now.get_day_of_month(), now.get_hour(), now.get_minute()));
    }

    /**
     * what: 0 add, 1 change the shortcut on `line`, 2 remove it. Returns the new
     * `file`, or why not as `ar` and `en`.
     */
    edit(what, line, [a, b], names, text, file) {
        const lengths = this._give(names, text, file);
        return this._said(this._wasm.qallap_edit(what, line, a, b, lengths[0], lengths[1]));
    }

    /** The examples, the suggestions still free, and what else is handed out. */
    offers(file) {
        this._give(file);
        return this._said(this._wasm.qallap_offers());
    }

    settings(file) {
        this._give(file);
        return this._said(this._wasm.qallap_settings());
    }

    /** The settings file with `key` set to `value`. */
    set(key, value, file) {
        const lengths = this._give(key, value, file);
        return this._said(this._wasm.qallap_set(lengths[0], lengths[1])).file;
    }

    /** Hands texts to the next call, and returns their lengths in bytes. */
    _give(...texts) {
        const parts = texts.map(text => this._encoder.encode(text));
        const total = parts.reduce((sum, part) => sum + part.length, 0);
        const at = this._wasm.qallap_text(total);
        // A new view each time: the memory moves when it grows.
        const room = new Uint8Array(this._wasm.memory.buffer, at, total);
        let used = 0;
        for (const part of parts) {
            room.set(part, used);
            used += part.length;
        }
        return parts.map(part => part.length);
    }

    _said(length) {
        const bytes = new Uint8Array(this._wasm.memory.buffer, this._wasm.qallap_said(), length);
        return JSON.parse(this._decoder.decode(bytes));
    }
}
