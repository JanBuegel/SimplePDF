Blattwerk for Linux (portable)
==============================

Presenter view for PDFs: the projector shows the current page fullscreen, your screen shows a
live preview, the next page and all pages. Remote control via OSC (UDP 9000).

Start
-----

    ./blattwerk ~/Talks              # a folder of PDFs, or a single PDF
    ./blattwerk --help               # all options

Keep libpdfium.so next to the blattwerk binary; Blattwerk loads it from there.

Linux notes
-----------

- Needs a desktop with Vulkan or OpenGL drivers (Mesa is enough) and Wayland or X11.
- Under Wayland, dropping files onto the window does not work. Pass the folder as argument.
  Starting with `env -u WAYLAND_DISPLAY ./blattwerk` runs Blattwerk under X11 (XWayland), where
  drag & drop works.
- "Clicker global" (page keys while another program has focus) is Windows only. On Linux the
  clicker works while a Blattwerk window has focus.
- Log file: ~/.local/state/blattwerk/blattwerk.log
- Settings via environment variables, e.g. BLATTWERK_OUTPUT_BACKEND=gl. See the README on
  https://github.com/JanBuegel/SimplePDF

Licences: Pdfium is under the licence in LICENSE.pdfium.
