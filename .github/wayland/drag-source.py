"""A small window to drag a film and a folder of episodes from, offered the way a file manager does (text/uri-list)."""
import pathlib
import gi

gi.require_version("Gtk", "3.0")
from gi.repository import Gdk, GLib, Gtk  # noqa: E402

root = pathlib.Path("/tmp/drop")
episodes = root / "Città & Co"
files = [root / "Blade.Runner.1982.1080p.mkv", episodes]
for f in (files[0], episodes / "Twin.Peaks.S02E07.mkv", episodes / "Twin.Peaks.S02E08.mkv"):
    f.parent.mkdir(parents=True, exist_ok=True)
    if not f.exists():
        f.write_bytes(b"not a real video")
GLib.set_prgname("drag-source")
w = Gtk.Window(title="Source")
box = Gtk.EventBox()
box.add(Gtk.Label(label="a film and a folder"))
box.drag_source_set(Gdk.ModifierType.BUTTON1_MASK, [], Gdk.DragAction.COPY | Gdk.DragAction.MOVE)
box.drag_source_add_uri_targets()
box.connect("drag-begin", lambda *_: print("begin", flush=True))
box.connect("drag-end", lambda *_: print("end", flush=True))
box.connect("drag-data-get", lambda _w, _c, data, *_: (print("asked", flush=True), data.set_uris([f.as_uri() for f in files])))
w.add(box)
w.show_all()
Gtk.main()
