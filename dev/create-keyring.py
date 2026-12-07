# Dev helper: create the default Secret Service collection on a Linux system without one (shows a password dialog).
import dbus, dbus.mainloop.glib
from gi.repository import GLib
dbus.mainloop.glib.DBusGMainLoop(set_as_default=True)
bus = dbus.SessionBus()
svc = dbus.Interface(bus.get_object("org.freedesktop.secrets", "/org/freedesktop/secrets"), "org.freedesktop.Secret.Service")
coll, prompt = svc.CreateCollection({"org.freedesktop.Secret.Collection.Label": dbus.String("Login")}, "default")
print("collection:", coll, "prompt:", prompt)
if prompt != "/":
    loop = GLib.MainLoop()
    def done(dismissed, result):
        print("dismissed" if dismissed else f"created: {result}")
        loop.quit()
    p = bus.get_object("org.freedesktop.secrets", prompt)
    p.connect_to_signal("Completed", done, dbus_interface="org.freedesktop.Secret.Prompt")
    dbus.Interface(p, "org.freedesktop.Secret.Prompt").Prompt("")
    GLib.timeout_add_seconds(180, loop.quit)
    loop.run()
