// The window's reading and writing, on real files. Run by run.js, which gives
// XDG_CONFIG_HOME a folder of its own.
//   files.js MODULES WASM
import GLib from 'gi://GLib';

const [modules, wasm] = ARGV;
const {load, save} = await import(`file://${modules}/prefs-files.js`);
const {Logic} = await import(`file://${modules}/prefs-core.js`);

const folder = GLib.build_filenamev([GLib.get_user_config_dir(), 'qallap']);
const path = `${folder}/shortcuts.txt`;
const bytes = () => [...GLib.file_get_contents(path)[1]];
const encode = text => [...new TextEncoder().encode(text)];

function check(right, what) {
    if (!right)
        throw new Error(what);
}

const {frame, slowed} = await import(`file://${modules}/prefs-scene.js`);
const word = ms => frame('fixWord', false, ms, '').text;
check(word(0) === 'lvpfh' && word(2000) === 'مرحبا', 'the pictured word');
check(word(4500 + 2000) === 'مرحبا', 'the picture repeats');
check(slowed(3000) === 2000, 'one and a half times slower');

check(GLib.get_user_config_dir() === GLib.getenv('XDG_CONFIG_HOME'), 'not the test folder');
check(load('shortcuts.txt') === '', 'no file');

// As a Windows program leaves a file: a mark at the start and CR LF.
const before = '\ufeff# mine\r\na = one\r\nnot a shortcut\r\n';
check(save('shortcuts.txt', before), 'the first save, which makes the folder');
const logic = new Logic(wasm);
const {file} = logic.edit(0, 0, [1, 3], 'b', 'two', load('shortcuts.txt'));
check(save('shortcuts.txt', file), 'the second save');
check(`${bytes()}` === `${encode(`${before}b = two\r\n`)}`, `rewritten: ${bytes()}`);

check(!save('shortcuts.txt', 'a'.repeat(1048577)), 'too long a file was saved');
check(load('shortcuts.txt') === file, 'changed by a refused save');
check(!save('other.txt', 'x'), 'a fourth file');

GLib.file_set_contents(path, new Uint8Array([0x61, 0xff]));
check(load('shortcuts.txt') === null, 'not UTF-8 counts as unreadable');
check(save('shortcuts.txt', ''), 'emptying');
check(load('shortcuts.txt') === '', 'an empty file');
print('ok');
