#!/usr/bin/python3
"""Stands in for a music player in the hidden session: player.py <title>|<artist>...

Plays the first, without a sound, and goes on to the next when asked to. Prints what it is asked for.
"""
import sys
import dbus
import dbus.service
from dbus.mainloop.glib import DBusGMainLoop
from gi.repository import GLib

ABOUT = "org.mpris.MediaPlayer2"
PLAYER = f"{ABOUT}.Player"
PROPERTIES = dbus.PROPERTIES_IFACE


class Player(dbus.service.Object):
    playing, track = True, 0

    @dbus.service.method(PROPERTIES, in_signature="s", out_signature="a{sv}")
    def GetAll(self, interface):
        if interface == ABOUT:
            return {"Identity": "Hidden player"}
        title, artist = tracks[self.track].split("|")
        track = {"xesam:title": title, "xesam:artist": dbus.Array([artist] if artist else [], signature="s")}
        return {
            "PlaybackStatus": "Playing" if self.playing else "Paused",
            "Metadata": dbus.Dictionary(track, signature="sv"),
            "CanControl": True,
            "CanPlay": True,
            "CanPause": True,
            "CanGoNext": self.track + 1 < len(tracks),
        }

    @dbus.service.signal(PROPERTIES, signature="sa{sv}as")
    def PropertiesChanged(self, interface, changed, gone):
        print("player:", "playing" if self.playing else "paused", self.track, flush=True)

    @dbus.service.method(PLAYER)
    def PlayPause(self):
        self.playing = not self.playing
        self.PropertiesChanged(PLAYER, self.GetAll(PLAYER), [])

    @dbus.service.method(PLAYER)
    def Next(self):
        self.track += 1
        self.PropertiesChanged(PLAYER, self.GetAll(PLAYER), [])


tracks = sys.argv[1:]
DBusGMainLoop(set_as_default=True)
bus = dbus.SessionBus()
name = dbus.service.BusName(f"{ABOUT}.hidden", bus)
player = Player(bus, "/org/mpris/MediaPlayer2")
GLib.MainLoop().run()
