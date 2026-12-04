"""AT-SPI helpers shared by the accessibility scripts.

AccessKit exposes the window only while the session's accessibility bus
reports IsEnabled, which a screen reader normally turns on. a11y_session
turns it on for the run and puts back whatever value it found.
"""
import contextlib
import subprocess
import time

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi, Gio, GLib  # noqa: E402

APP = "cleaner-ui"
POLL_SECS = 0.2
START_TIMEOUT = 20
STEP_TIMEOUT = 5

A11Y_BUS = "org.a11y.Bus"
A11Y_PATH = "/org/a11y/bus"
A11Y_STATUS = "org.a11y.Status"
IS_ENABLED = "IsEnabled"
PROPERTIES = "org.freedesktop.DBus.Properties"


def _status(call, args, reply):
  bus = Gio.bus_get_sync(Gio.BusType.SESSION, None)
  return bus.call_sync(
    A11Y_BUS, A11Y_PATH, PROPERTIES, call, args, reply,
    Gio.DBusCallFlags.NONE, -1, None,
  )


def _enabled():
  got = _status("Get", GLib.Variant("(ss)", (A11Y_STATUS, IS_ENABLED)), GLib.VariantType("(v)"))
  return got.unpack()[0]


def _set_enabled(on):
  value = GLib.Variant("(ssv)", (A11Y_STATUS, IS_ENABLED, GLib.Variant("b", on)))
  _status("Set", value, None)


def wait(pred, timeout=STEP_TIMEOUT):
  """First truthy value of pred within timeout seconds, else None. A
  node can vanish between frames, so lookup errors count as not yet."""
  end = time.time() + timeout
  while time.time() < end:
    try:
      got = pred()
    except GLib.Error:
      got = None
    if got:
      return got
    time.sleep(POLL_SECS)
  return None


def app_node():
  desktop = Atspi.get_desktop(0)
  for i in range(desktop.get_child_count()):
    a = desktop.get_child_at_index(i)
    if a and a.get_name() == APP:
      return a
  return None


def _walk(node, out):
  node.clear_cache()
  out.append(node)
  for i in range(node.get_child_count()):
    child = node.get_child_at_index(i)
    if child:
      _walk(child, out)
  return out


def nodes():
  a = app_node()
  return _walk(a, []) if a else []


def find(role, name=None, prefix=None):
  """First node with role, matching name exactly or starting with prefix."""
  for n in nodes():
    if n.get_role_name() != role:
      continue
    label = n.get_name() or ""
    if name is not None and label != name:
      continue
    if prefix is not None and not label.startswith(prefix):
      continue
    return n
  return None


def states(node):
  return [Atspi.StateType(s).value_nick for s in node.get_state_set().get_states()]


def click(node):
  act = node.get_action_iface()
  if not act or act.get_n_actions() == 0:
    raise RuntimeError(f"{node.get_role_name()} {node.get_name()!r} has no action")
  act.do_action(0)


@contextlib.contextmanager
def a11y_session(binary):
  """Runs binary with the accessibility bus enabled, then restores the
  bus flag and stops the app if it is still running."""
  was = _enabled()
  _set_enabled(True)
  proc = subprocess.Popen([binary], stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
  try:
    if wait(app_node, START_TIMEOUT) is None:
      raise RuntimeError(f"{APP} never appeared on the accessibility bus")
    yield proc
  finally:
    if proc.poll() is None:
      proc.terminate()
      proc.wait()
    _set_enabled(was)
