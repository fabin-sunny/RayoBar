# global-hotkey 0.11.0 for Linux

Source from [global-hotkey 0.11.0](https://crates.io/crates/global-hotkey/0.11.0).
Original copyright and MIT and Apache-2.0 licenses retained. Windows uses
the unmodified registry release. This copy contains the Linux backend only.

The only behavioral patch is in src/platform_impl/x11/mod.rs. Replace the
unconditional 50 ms sleep with rustix poll on the existing X11 connection.
Keep the timeout so channel messages still work. Re-evaluate when upgrading.
The reduced manifest omits unrelated platforms, dev dependencies and examples.
