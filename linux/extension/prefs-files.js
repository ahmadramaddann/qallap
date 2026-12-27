// Qallap's three files. Nothing else in the extension writes anything.
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';

import {MAX_BYTES, configFile, readFile} from './shortcuts.js';

const WRITABLE = ['shortcuts.txt', 'settings.ini', 'welcomed'];

/**
 * The text of one of the files: '' if there is none yet, null if it is there but
 * cannot be read, and then it must be left alone.
 */
export function load(name) {
    const path = configFile(name);
    const text = readFile(path);
    if (text === null)
        return '';
    if (text !== '')
        return text;
    const empty = GLib.file_test(path, GLib.FileTest.IS_REGULAR) &&
        GLib.MappedFile.new(path, false).get_length() === 0;
    return empty ? '' : null;
}

export function exists(name) {
    return readFile(configFile(name)) !== null;
}

/** Replaces the file in one step, so it is never left half written. */
export function save(name, text) {
    if (!WRITABLE.includes(name))
        return false;
    const path = configFile(name);
    try {
        GLib.mkdir_with_parents(GLib.path_get_dirname(path), 0o700);
        const bytes = new TextEncoder().encode(text);
        // A longer file would not be read again.
        if (bytes.length > MAX_BYTES)
            return false;
        const file = Gio.File.new_for_path(path);
        if (bytes.length === 0) {
            file.replace(null, false, Gio.FileCreateFlags.NONE, null).close(null);
            return true;
        }
        file.replace_contents(bytes, null, false, Gio.FileCreateFlags.NONE, null);
        return true;
    } catch (error) {
        console.warn(`Qallap did not save ${name}: ${error.message}`);
        return false;
    }
}
