#!/usr/bin/env python3
"""Prints the Cleaner window's accessibility tree: role, name, states and
actions of every node, as a screen reader sees them.

  scripts/a11y_dump.py [path/to/cleaner-ui] [seconds to wait first]

Starts the app with the accessibility bus enabled, waits for the scan,
prints the tree and quits. Linux only.
"""
import sys
from pathlib import Path

from a11y_common import a11y_session, app_node, find, states, wait

DEFAULT_BINARY = Path(__file__).resolve().parent.parent / "target/debug/cleaner-ui"
SCAN_TIMEOUT = 90


def actions(node):
  act = node.get_action_iface()
  if not act:
    return []
  # get_action_name is deprecated and Accessible.get_name takes no index.
  return [act.get_localized_name(i) for i in range(act.get_n_actions())]


def dump(node, depth=0):
  node.clear_cache()
  pad = "  " * depth
  print(f"{pad}{node.get_role_name()} {node.get_name()!r} {states(node)} {actions(node)}")
  for i in range(node.get_child_count()):
    child = node.get_child_at_index(i)
    if child:
      dump(child, depth + 1)


def main():
  binary = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_BINARY
  timeout = float(sys.argv[2]) if len(sys.argv) > 2 else SCAN_TIMEOUT
  if not binary.exists():
    print(f"[-] {binary} not found, run cargo build --workspace first")
    return 1

  with a11y_session(str(binary)):
    if not wait(lambda: find("button", "Scan again"), timeout):
      print("[!] scan did not finish, printing the tree as it is")
    dump(app_node())
  return 0


if __name__ == "__main__":
  sys.exit(main())
