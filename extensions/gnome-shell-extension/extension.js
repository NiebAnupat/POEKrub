import Gio from 'gi://Gio';
import Meta from 'gi://Meta';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import { Extension } from 'resource:///org/gnome/shell/extensions/extension.js';

const IFACE_XML = `
<node>
  <interface name="org.poekrub.OverlayBridge">
    <method name="GetPointer">
      <arg type="i" direction="out" name="x"/>
      <arg type="i" direction="out" name="y"/>
    </method>
    <method name="PositionWindow">
      <arg type="s" direction="in" name="title"/>
      <arg type="i" direction="in" name="x"/>
      <arg type="i" direction="in" name="y"/>
      <arg type="b" direction="out" name="ok"/>
    </method>
  </interface>
</node>`;

export default class PoekrubOverlayBridgeExtension extends Extension {
    enable() {
        this._dbusImpl = Gio.DBusExportedObject.wrapJSObject(IFACE_XML, this);
        this._dbusImpl.export(Gio.DBus.session, '/org/poekrub/OverlayBridge');
    }

    disable() {
        if (this._dbusImpl) {
            this._dbusImpl.unexport();
            this._dbusImpl = null;
        }
    }

    GetPointer() {
        const [x, y] = global.get_pointer();
        return [Math.round(x), Math.round(y)];
    }

    PositionWindow(title, x, y) {
        const actors = global.get_window_actors();
        const monitor = Main.layoutManager.currentMonitor;
        const margin = 16;

        for (const actor of actors) {
            const win = actor.meta_window;
            if (!win || !win.get_title())
                continue;
            if (!win.get_title().includes(title))
                continue;

            const rect = win.get_frame_rect();
            let targetX = x + margin;
            let targetY = y + margin;

            if (monitor) {
                const maxX = monitor.x + monitor.width - rect.width - 8;
                const maxY = monitor.y + monitor.height - rect.height - 8;
                targetX = Math.max(monitor.x + 8, Math.min(targetX, maxX));
                targetY = Math.max(monitor.y + 8, Math.min(targetY, maxY));
            }

            win.move_frame(true, targetX, targetY);
            win.make_above();
            win.activate(global.get_current_time());
            return true;
        }
        return false;
    }
}
