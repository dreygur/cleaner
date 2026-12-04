#!/usr/bin/env python3
"""Drives the Cleaner window through AT-SPI only, the way a screen reader
or voice control would, and checks what it announces at each step.

  scripts/a11y_test.py [path/to/cleaner-ui]   (default target/debug/cleaner-ui)

Linux only. The scan reads the real home directory, but nothing is
deleted: the confirm dialog is always left with Back, and no saved
setting is toggled. Exits 1 when a check fails.
"""
import sys
from pathlib import Path

from a11y_common import Atspi, a11y_session, app_node, click, find, nodes, wait

DEFAULT_BINARY = Path(__file__).resolve().parent.parent / "target/debug/cleaner-ui"
SCAN_TIMEOUT = 90
QUIT_TIMEOUT = 10

# A group the default rules always report, at the bottom of the list, so
# pressing it proves off screen rows still work.
LOW_GROUP = "Trash"
# A safe group to tick; also near the bottom.
PICK_GROUP = "Compiled Python bytecode"
# The widest row, used to see the window size change.
WIDE_GROUP = "Cargo build output"
NOTHING_PICKED = "Delete 0 B…"
THEMES = ["System", "Light", "Dark"]


class Run:
  """Collects check results and prints each as it lands."""

  def __init__(self):
    self.results = []

  def check(self, label, ok, detail=""):
    self.results.append(bool(ok))
    mark = "+" if ok else "-"
    print(f"[{mark}] {label} {detail}".rstrip())
    return ok

  def failed(self):
    return self.results.count(False)


def checked(role, name):
  n = find(role, name)
  return n is not None and n.get_state_set().contains(Atspi.StateType.CHECKED)


def name_of(node):
  return repr(node.get_name()) if node else ""


def sort(run):
  click(find("radio button", "Untouched"))
  run.check("sort switches to Untouched",
    wait(lambda: checked("radio button", "Untouched") and not checked("radio button", "Size")))
  click(find("radio button", "Size"))
  run.check("sort switches back to Size", wait(lambda: checked("radio button", "Size")))


def open_group(run):
  # The adapter drops the expanded state, so opening shows as new rows.
  before = len(nodes())
  click(find("button", LOW_GROUP))
  run.check("off screen group opens and lists its folders",
    wait(lambda: len(nodes()) > before), f"{before} -> {len(nodes())} nodes")
  click(find("button", LOW_GROUP))
  run.check("group closes", wait(lambda: len(nodes()) == before))


def confirm(run):
  click(find("check box", PICK_GROUP))
  run.check("checkbox ticks", wait(lambda: checked("check box", PICK_GROUP)))
  delete = wait(lambda: None if find("button", NOTHING_PICKED) else find("button", prefix="Delete"))
  if not run.check("Delete button shows the selected size", delete, name_of(delete)):
    return

  click(delete)
  dialog = wait(lambda: find("alert"))
  run.check("confirm dialog opens", dialog, name_of(dialog))
  run.check("dialog names its Delete", find("button", delete.get_name().rstrip("…")))
  back = find("button", "Back")
  if not run.check("dialog offers Back", back):
    return
  click(back)
  run.check("Back closes the dialog", wait(lambda: find("alert") is None))

  click(find("button", "Clear selection"))
  run.check("Clear selection unticks", wait(lambda: not checked("check box", PICK_GROUP)))


def settings(run):
  click(find("button", "Settings"))
  switch = wait(lambda: find("toggle button"))
  run.check("Settings lists search folders as switches", switch, name_of(switch))
  themes = [n.get_name() for n in nodes() if n.get_role_name() == "radio button"]
  run.check("Settings offers the theme choices", themes == THEMES, repr(themes))
  back = find("button", prefix="Back")
  if not run.check("Settings has a way back", back, name_of(back)):
    return
  click(back)
  run.check("back on the results", wait(lambda: find("button", "Scan again")))


def window(run):
  # Wayland hides the frame's size, so a full width row stands in for it.
  def width():
    return find("button", WIDE_GROUP).get_extents(Atspi.CoordType.WINDOW).width

  start = width()
  click(find("button", "Maximize"))
  wide = wait(lambda: (lambda w: w if w > start else None)(width()))
  run.check("Maximize widens the window", wide, f"row {start} -> {wide}")
  click(find("button", "Maximize"))
  back = wait(lambda: (lambda w: w if w == start else None)(width()))
  run.check("Maximize again restores it", back, f"row -> {back}")

  click(find("button", "Close"))
  run.check("Close quits the app", wait(lambda: app_node() is None, QUIT_TIMEOUT))


def main():
  binary = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_BINARY
  if not binary.exists():
    print(f"[-] {binary} not found, run cargo build --workspace first")
    return 1

  run = Run()
  with a11y_session(str(binary)):
    run.check("app on the accessibility bus", True)
    if not run.check("scan finishes", wait(lambda: find("button", "Scan again"), SCAN_TIMEOUT)):
      return 1
    for step in (sort, open_group, confirm, settings, window):
      step(run)

  print(f"\n[*] {len(run.results) - run.failed()}/{len(run.results)} passed")
  return 1 if run.failed() else 0


if __name__ == "__main__":
  sys.exit(main())
