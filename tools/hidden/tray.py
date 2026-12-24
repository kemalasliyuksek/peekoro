#!/usr/bin/python3
"""Stands in for the system tray in the hidden session: tray.py <second>:<what>...

<what> is "click" for the icon, "menu" to print the menu, or the place of an entry in it, from 0 and
with the lines between them.
"""
import sys
import dbus
import dbus.service
from dbus.mainloop.glib import DBusGMainLoop
from gi.repository import GLib

WATCHER, ITEM, MENU = "org.kde.StatusNotifierWatcher", "org.kde.StatusNotifierItem", "com.canonical.dbusmenu"
PROPERTIES = dbus.PROPERTIES_IFACE


class Watcher(dbus.service.Object):
    item = None

    @dbus.service.method(WATCHER, in_signature="s", sender_keyword="sender")
    def RegisterStatusNotifierItem(self, service, sender=None):
        path = service if service.startswith("/") else "/StatusNotifierItem"
        self.item = bus.get_object(sender if service.startswith("/") else service, path)
        print("tray: registered", flush=True)

    @dbus.service.method(PROPERTIES, in_signature="ss", out_signature="v")
    def Get(self, _, name):
        return self.GetAll(_)[name]

    @dbus.service.method(PROPERTIES, in_signature="s", out_signature="a{sv}")
    def GetAll(self, _):
        items = dbus.Array([], signature="s")
        return {"IsStatusNotifierHostRegistered": True, "ProtocolVersion": 0, "RegisteredStatusNotifierItems": items}


def menu():
    path = watcher.item.Get(ITEM, "Menu", dbus_interface=PROPERTIES)
    found = dbus.Interface(bus.get_object(watcher.item.bus_name, path), MENU)
    entries = found.GetLayout(0, -1, dbus.Array([], signature="s"))[1][2]
    return found, [(entry[0], entry[1].get("label", entry[1].get("type", ""))) for entry in entries]


def act(what):
    if not watcher.item:
        print("tray: nobody registered", flush=True)
    elif what == "click":
        watcher.item.Activate(0, 0, dbus_interface=ITEM)
    elif what == "menu":
        icons = watcher.item.Get(ITEM, "IconPixmap", dbus_interface=PROPERTIES)
        print("tray:", [str(label) for _, label in menu()[1]], "icons", [int(icon[0]) for icon in icons], flush=True)
    else:
        found, entries = menu()
        found.Event(entries[int(what)][0], "clicked", "", dbus.UInt32(0))


DBusGMainLoop(set_as_default=True)
bus = dbus.SessionBus()
name = dbus.service.BusName(WATCHER, bus)
watcher = Watcher(bus, "/StatusNotifierWatcher")
for step in sys.argv[1:]:
    second, what = step.split(":")
    GLib.timeout_add(int(float(second) * 1000), lambda what=what: act(what))
GLib.MainLoop().run()
