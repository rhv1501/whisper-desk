import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Meta from 'gi://Meta';
import Shell from 'gi://Shell';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

const IFACE_XML = `
<node>
  <interface name="org.whisperdesk.GnomeBridge">
    <method name="Ping">
      <arg type="s" name="reply" direction="out"/>
    </method>
    <signal name="ShortcutTriggered">
      <arg type="s" name="action"/>
    </signal>
  </interface>
</node>`;

class BridgeService {
    Ping() {
        return 'whisperdesk-gnome-bridge-ok';
    }
}

export default class WhisperDeskExtension extends Extension {
    enable() {
        this._settings = this.getSettings();
        this._service = new BridgeService();
        this._exported = Gio.DBusExportedObject.wrapJSObject(IFACE_XML, this._service);
        this._exported.export(Gio.DBus.session, '/org/whisperdesk/GnomeBridge');
        this._busOwnerId = Gio.bus_own_name(
            Gio.BusType.SESSION,
            'org.whisperdesk.GnomeBridge',
            Gio.BusNameOwnerFlags.ALLOW_REPLACEMENT | Gio.BusNameOwnerFlags.REPLACE,
            null,
            null,
            null
        );

        Main.wm.addKeybinding(
            'toggle-shortcut',
            this._settings,
            Meta.KeyBindingFlags.IGNORE_AUTOREPEAT,
            Shell.ActionMode.NORMAL | Shell.ActionMode.OVERVIEW,
            () => {
                if (this._exported) {
                    this._exported.emit_signal(
                        'ShortcutTriggered',
                        new GLib.Variant('(s)', ['toggle'])
                    );
                }
            }
        );
    }

    disable() {
        Main.wm.removeKeybinding('toggle-shortcut');
        if (this._busOwnerId) {
            Gio.bus_unown_name(this._busOwnerId);
            this._busOwnerId = null;
        }
        if (this._exported) {
            this._exported.unexport();
            this._exported = null;
        }
        this._service = null;
        this._settings = null;
    }
}

