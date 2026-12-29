// The "Shortcuts" page: the table, the boxes to change it, and a try box.
import Adw from 'gi://Adw';
import GLib from 'gi://GLib';
import Gtk from 'gi://Gtk';

import {exists, load, save} from './prefs-files.js';
import {button, tryGroup, typed} from './prefs-widgets.js';

const FILE = 'shortcuts.txt';

export class ShortcutsPage {
    /** app: {window, logic, words, pair} */
    constructor(app, draft) {
        this._app = app;
        const {say} = app.words;
        this._selected = null;
        this.page = new Adw.PreferencesPage({
            name: 'shortcuts', title: say('shortcuts'), icon_name: 'input-keyboard-symbolic',
        });

        const edit = new Adw.PreferencesGroup({title: say('edit')});
        this.editGroup = edit;
        this._name = new Adw.EntryRow({title: say('name')});
        const equals = new Gtk.Label({label: '='});
        equals.add_css_class('title-2');
        this._name.add_prefix(equals);
        this._output = new Adw.EntryRow({title: say('output')});
        for (const row of [this._name, this._output]) {
            row.connect('entry-activated', () => this._enter());
            row.connect('changed', () => this._showButtons());
            edit.add(row);
        }

        this._suggest = button(say('suggestions'), () => this._showSuggestions());
        this._add = button(say('add'), () => this._change(0), 'suggested-action');
        this._save = button(say('saveChange'), () => this._change(1));
        this._delete = button(say('delete'), () => this._confirmDelete(), 'destructive-action');
        this._clear = button(say('clear'), () => this._select(null));
        // What fills the boxes, then what is done with them.
        for (const row of [
            [
                button(say('insertDate'), () => this._insert('{date}')),
                button(say('insertTime'), () => this._insert('{time}')),
                this._suggest,
            ],
            [this._add, this._save, this._delete, this._clear],
        ]) {
            const buttons = new Adw.WrapBox({child_spacing: 6, line_spacing: 6, margin_top: 12});
            for (const widget of row)
                buttons.append(widget);
            edit.add(buttons);
        }
        this._message = new Gtk.Label({wrap: true, xalign: 0, margin_top: 6});
        this._message.visible = false;
        edit.add(this._message);
        this.page.add(edit);

        const table = new Adw.PreferencesGroup();
        this._list = new Gtk.ListBox({selection_mode: Gtk.SelectionMode.SINGLE});
        this._list.add_css_class('boxed-list');
        this._list.set_placeholder(new Gtk.Label({
            label: say('none'), margin_top: 12, margin_bottom: 12,
        }));
        this._list.connect('row-activated', (_, row) => this._select(row.entry));
        table.add(this._list);
        this.page.add(table);

        const trial = tryGroup(say);
        trial.box.title = say('tryShortcuts');
        this.page.add(trial.group);

        this._first();
        this._reload();
        if (draft) {
            this._selected = this._entries.find(e => e.names === draft.selected) ?? null;
            this._name.text = draft.name;
            this._output.text = draft.output;
        }
        this._showButtons();
    }

    /** What is in the boxes, to keep across a change of language. */
    draft() {
        return {
            name: this._name.text, output: this._output.text,
            selected: this._selected?.names ?? null,
        };
    }

    /** Whether closing would lose what was typed. */
    unsaved() {
        const name = this._name.text.trim();
        const output = this._output.text;
        return (name !== '' || output.trim() !== '') &&
            !this._entries.some(e => e.names === this._name.text && e.text === output);
    }

    /** A first visit writes the examples, as Windows does. */
    _first() {
        if (!exists(FILE))
            save(FILE, this._app.logic.offers('').example);
    }

    _reload() {
        this._loaded = load(FILE);
        this._entries = this._loaded === null ? [] : this._app.logic.rows(this._loaded);
        const selected = this._selected?.names;
        this._selected = null;
        this._list.remove_all();
        for (const entry of this._entries) {
            const row = new Adw.ActionRow({
                title: typed(entry.names), subtitle: entry.shown,
                use_markup: false, activatable: true, subtitle_lines: 2,
            });
            row.entry = entry;
            this._list.append(row);
            if (entry.names === selected) {
                this._selected = entry;
                this._list.select_row(row);
            }
        }
        this._showOffers();
        this._tell(this._loaded === null ? this._app.words.say('unreadable') : '');
    }

    _showOffers() {
        this._offers = this._app.logic.offers(this._loaded ?? '').groups
            .filter(group => group.items.length);
        this._suggest.sensitive = this._loaded !== null && this._offers.length > 0;
    }

    /** A tab for each group, a box for each shortcut, and one button for all. */
    _showSuggestions() {
        const {say} = this._app.words;
        const picked = new Set();
        const stack = new Gtk.Stack();
        const add = button(say('addChosen'), () => {
            dialog.close();
            this._addAll([...picked]);
        }, 'suggested-action');
        const count = () => {
            add.label = `${say('addChosen')} (${picked.size})`;
            add.sensitive = picked.size > 0;
        };
        for (const group of this._offers) {
            const list = new Gtk.ListBox({selection_mode: Gtk.SelectionMode.NONE});
            list.add_css_class('boxed-list');
            for (const item of group.items) {
                const [name, text] = item;
                const row = new Adw.ActionRow({title: text, subtitle: typed(name), use_markup: false});
                const tick = new Gtk.CheckButton({valign: Gtk.Align.CENTER});
                tick.connect('toggled', () => {
                    if (tick.active)
                        picked.add(item);
                    else
                        picked.delete(item);
                    count();
                });
                row.add_prefix(tick);
                row.activatable_widget = tick;
                list.append(row);
            }
            stack.add_titled(list, group.en, this._app.arabic ? group.ar : group.en);
        }
        count();
        const box = new Gtk.Box({
            orientation: Gtk.Orientation.VERTICAL, spacing: 12,
            margin_top: 12, margin_bottom: 12, margin_start: 12, margin_end: 12,
        });
        box.append(new Gtk.StackSwitcher({stack, halign: Gtk.Align.CENTER}));
        box.append(new Gtk.ScrolledWindow({
            child: stack, vexpand: true, hscrollbar_policy: Gtk.PolicyType.NEVER,
        }));
        add.halign = Gtk.Align.CENTER;
        box.append(add);
        const view = new Adw.ToolbarView({content: box});
        view.add_top_bar(new Adw.HeaderBar());
        const dialog = new Adw.Dialog({
            title: say('suggestions'), child: view, content_width: 520, content_height: 460,
        });
        dialog.present(this._app.window);
    }

    /** Adds every one of `picks` to the file in one write. */
    _addAll(picks) {
        const {say} = this._app.words;
        const current = load(FILE);
        if (current === null || current !== this._loaded) {
            this._reload();
            this._tell(say(current === null ? 'unreadable' : 'changed'));
            this._showButtons();
            return;
        }
        let file = current;
        for (const [name, text] of picks)
            file = this._app.logic.edit(0, 0, this._app.pair, name, text, file).file ?? file;
        if (file === current)
            return;
        if (!save(FILE, file)) {
            this._tell(say('notSaved'));
            return;
        }
        this._reload();
        this._showButtons();
        this._tell(say('saved'));
    }

    _select(entry) {
        this._selected = entry;
        this._name.text = entry?.names ?? '';
        this._output.text = entry?.text ?? '';
        if (!entry)
            this._list.unselect_all();
        this._tell('');
        this._showButtons();
    }

    _showButtons() {
        const readable = this._loaded !== null;
        const typed = this._name.text !== '' || this._output.text !== '';
        this._add.sensitive = readable;
        this._save.sensitive = readable && this._selected !== null;
        this._delete.sensitive = readable && this._selected !== null;
        this._clear.sensitive = typed || this._selected !== null;
    }

    /** Enter saves over the chosen row while the box keeps one of its names. */
    _enter() {
        const split = names => names.split(/[,،]/).map(n => n.trim().replace(/^=+/, ''));
        const kept = this._selected &&
            split(this._selected.names).some(n => split(this._name.text).includes(n));
        this._change(kept ? 1 : 0);
    }

    _insert(mark) {
        const at = this._output.get_position();
        const chars = [...this._output.text];
        chars.splice(at, 0, ...mark);
        this._output.text = chars.join('');
        this._output.grab_focus_without_selecting();
        this._output.set_position(at + mark.length);
    }

    _confirmDelete() {
        const {say} = this._app.words;
        const dialog = new Adw.AlertDialog({
            heading: say('confirmDelete'), body: typed(this._selected.names),
        });
        dialog.add_response('cancel', say('cancel'));
        dialog.add_response('delete', say('delete'));
        dialog.set_response_appearance('delete', Adw.ResponseAppearance.DESTRUCTIVE);
        dialog.default_response = 'cancel';
        dialog.close_response = 'cancel';
        dialog.connect('response', (_, response) => {
            if (response === 'delete')
                this._change(2);
        });
        dialog.present(this._app.window);
    }

    /** what: 0 add, 1 save over the chosen row, 2 delete it. */
    _change(what) {
        const {say} = this._app.words;
        const current = load(FILE);
        if (current === null || current !== this._loaded) {
            this._reload();
            this._tell(say(current === null ? 'unreadable' : 'changed'));
            this._showButtons();
            return;
        }
        if (what !== 0 && !this._selected)
            return;
        const answer = this._app.logic.edit(what, this._selected?.line ?? 0, this._app.pair,
            this._name.text, this._output.text, current);
        if (answer.file === undefined) {
            this._tell(this._app.arabic ? answer.ar : answer.en);
            return;
        }
        if (!save(FILE, answer.file)) {
            this._tell(say('notSaved'));
            return;
        }
        this._selected = null;
        this._name.text = '';
        this._output.text = '';
        this._reload();
        this._showButtons();
        this._tell(say('saved'));
        this._name.grab_focus();
    }

    _tell(text) {
        this._message.label = text;
        this._message.visible = text !== '';
        // Said aloud: the line appears away from where the keyboard is.
        if (text && this._message.get_root())
            this._message.announce(text, Gtk.AccessibleAnnouncementPriority.MEDIUM);
    }
}
