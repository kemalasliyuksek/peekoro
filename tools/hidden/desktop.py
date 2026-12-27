#!/usr/bin/python3
"""Stands in for the parts of KDE that Peeko controls, in the hidden session: desktop.py [quiet]

The lock, Spectacle, the brightness of two screens and Do Not Disturb. Prints what it is asked for.
With `quiet` the user has switched on Do Not Disturb already. For the volume the session needs a
`pactl` of its own.
"""
import sys
import dbus
import dbus.service
from dbus.mainloop.glib import DBusGMainLoop
from gi.repository import GLib

PROPERTIES = dbus.PROPERTIES_IFACE
SAVER, NOTICES = "org.freedesktop.ScreenSaver", "org.freedesktop.Notifications"
BRIGHT, SPECTACLE = "org.kde.ScreenBrightness", "org.kde.Spectacle"


def say(*words):
    print("desktop:", *words, flush=True)


class Saver(dbus.service.Object):
    @dbus.service.method(SAVER)
    def Lock(self):
        say("lock")


class Spectacle(dbus.service.Object):
    @dbus.service.method(SPECTACLE, in_signature="i")
    def RectangularRegion(self, pointer):
        say("screenshot", pointer)


class Screens(dbus.service.Object):
    @dbus.service.method(PROPERTIES, in_signature="s", out_signature="a{sv}")
    def GetAll(self, _):
        return {"DisplaysDBusNames": dbus.Array(["display0", "display1"], signature="s")}


class Screen(dbus.service.Object):
    def __init__(self, bus, name, most):
        super().__init__(bus, f"/org/kde/ScreenBrightness/{name}")
        self.name, self.most, self.now = name, most, most * 6 // 10

    @dbus.service.method(PROPERTIES, in_signature="s", out_signature="a{sv}")
    def GetAll(self, _):
        return {"MaxBrightness": dbus.Int32(self.most), "Brightness": dbus.Int32(self.now)}

    @dbus.service.method(f"{BRIGHT}.Display", in_signature="iu")
    def SetBrightness(self, value, flags):
        self.now = int(value)
        say("brightness", self.name, self.now, "of", self.most)


class Notices(dbus.service.Object):
    """The same as Plasma: whoever leaves the bus is quiet no longer."""
    own = "quiet" in sys.argv
    last = 0

    def __init__(self, bus):
        super().__init__(bus, "/org/freedesktop/Notifications")
        self.known = {}
        bus.add_signal_receiver(self.left, "NameOwnerChanged", "org.freedesktop.DBus")

    def left(self, name, _, new):
        for cookie in [c for c, owner in self.known.items() if owner == name and not new]:
            del self.known[cookie]
            say("quiet is over, its owner left", cookie)

    @dbus.service.method(PROPERTIES, in_signature="s", out_signature="a{sv}")
    def GetAll(self, _):
        return {"Inhibited": bool(self.own or self.known)}

    @dbus.service.method(NOTICES, in_signature="ssa{sv}", out_signature="u", sender_keyword="sender")
    def Inhibit(self, app, reason, _, sender=None):
        Notices.last += 1
        self.known[self.last] = sender
        say("quiet", self.last, app, reason)
        return self.last

    @dbus.service.method(NOTICES, in_signature="u")
    def UnInhibit(self, cookie):
        say("quiet is over", cookie, self.known.pop(cookie, "unknown") != "unknown")


DBusGMainLoop(set_as_default=True)
bus = dbus.SessionBus()
names = [dbus.service.BusName(name, bus) for name in (SAVER, NOTICES, BRIGHT, SPECTACLE)]
parts = [Saver(bus, "/ScreenSaver"), Spectacle(bus, "/"), Screens(bus, "/org/kde/ScreenBrightness"),
         Screen(bus, "display0", 10000), Screen(bus, "display1", 100), Notices(bus)]
GLib.MainLoop().run()
