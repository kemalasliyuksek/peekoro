#!/usr/bin/python3
"""Stands in for a music player in the hidden session: player.py <title>|<artist>|<seconds>|<picture>...

Plays the first, without a sound, and goes on to the next when asked to. Prints what it is asked for.
Without seconds it cannot be wound. With a + after them it is a live stream: it begins after an hour,
and its end moves on by another one after eight seconds. For its volume the session needs a `pactl` of its own.
"""
import sys
import time
import dbus
import dbus.service
from dbus.mainloop.glib import DBusGMainLoop
from gi.repository import GLib

ABOUT = "org.mpris.MediaPlayer2"
PLAYER = f"{ABOUT}.Player"
PROPERTIES = dbus.PROPERTIES_IFACE


class Player(dbus.service.Object):
    playing, track, position, at = True, 0, 0, time.time()
    grown = 0

    def grow(self):
        self.grown = 3600
        self.tell()

    def place(self):
        return self.position + (time.time() - self.at if self.playing else 0)

    def go(self, position):
        self.position, self.at = max(0, position), time.time()

    def tell(self):
        self.PropertiesChanged(PLAYER, self.GetAll(PLAYER), [])

    @dbus.service.method(PROPERTIES, in_signature="s", out_signature="a{sv}")
    def GetAll(self, interface):
        if interface == ABOUT:
            return {"Identity": "Hidden player"}
        title, artist, seconds, picture = (tracks[self.track].split("|") + ["", "", ""])[:4]
        track = {"xesam:title": title, "xesam:artist": dbus.Array([artist] if artist else [], signature="s")}
        track["mpris:trackid"] = dbus.ObjectPath(f"/track/{self.track}")
        if seconds:
            track["mpris:length"] = dbus.Int64((int(seconds.strip("+")) + self.grown) * 1000000)
        if picture:
            track["mpris:artUrl"] = picture
        return {
            "Position": dbus.Int64(self.place() * 1000000),
            "CanSeek": bool(seconds),
            "CanGoPrevious": self.track > 0,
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
        self.go(self.place())
        self.playing = not self.playing
        self.tell()

    @dbus.service.method(PLAYER)
    def Pause(self):
        if self.playing:
            self.PlayPause()

    @dbus.service.method(PLAYER)
    def Play(self):
        if not self.playing:
            self.PlayPause()

    @dbus.service.method(PLAYER)
    def Next(self):
        self.track += 1
        self.go(0)
        self.tell()

    @dbus.service.method(PLAYER)
    def Previous(self):
        self.track -= 1
        self.go(0)
        self.tell()

    @dbus.service.method(PLAYER, in_signature="x")
    def Seek(self, far):
        self.go(self.place() + far / 1000000)
        print("player: at", round(self.position), flush=True)

    @dbus.service.method(PLAYER, in_signature="ox")
    def SetPosition(self, track, position):
        self.go(position / 1000000)
        print("player: at", round(self.position), track, flush=True)


tracks = sys.argv[1:]
DBusGMainLoop(set_as_default=True)
bus = dbus.SessionBus()
name = dbus.service.BusName(f"{ABOUT}.hidden", bus)
player = Player(bus, "/org/mpris/MediaPlayer2")
if "+" in tracks[0]:
    player.go(3600)
    GLib.timeout_add_seconds(8, player.grow)
GLib.MainLoop().run()
