GLOWGRID FONTS
==============
The pixel typefaces of the Glowgrid language. None were generated: they are existing
open-source fonts. Every word is pixel type.

  Role                                   Font            Folder         Sizes
  -------------------------------------  --------------  -------------  -----------------
  UI chrome: labels, buttons, tabs,      Ark Pixel 12    ArkPixel/      12 px, 24 px
  small text, titles
  Reading text: body, messages, inputs,  Ark Pixel 10    ArkPixel/      20 px, 40/60 px
  display
  Numbers, code, hostnames, dates        VT323           VT323/         20 px
  Tiny upper-case labels                 Silkscreen      Silkscreen/    8 or 16 px

  Ark Pixel is a bitmap-grid font: use each cut ONLY at whole multiples of its grid
  (12 cut: 12, 24 px. 10 cut: 20, 40, 60 px). It has one weight, so never set
  font-weight 600/700 on it and set font-synthesis: none. Bold is the pixel bold:
  text-shadow: 1px 0 0 currentColor.

  Turn ligatures off wherever these are used (CSS: font-variant-ligatures: none):
  pixel faces can join "fi" into one glyph.

FILES
  ArkPixel/ArkPixel10-Regular.otf, ArkPixel12-Regular.otf   full proportional Latin fonts, for install
  ArkPixel/ArkPixel10-Regular.woff2, ArkPixel12-Regular.woff2   Latin subsets, for the web
  Web kits load the .woff2 files from this repo with @font-face and a relative URL
  (fonts/ArkPixel/*.woff2). Ark Pixel is not on Google Fonts, so Google Fonts links
  carry only Silkscreen and VT323.

INSTALL
  Windows: select the font files > right-click > Install (or "Install for all users").
  macOS:   double-click each font file > Install Font (Font Book).
  Linux:   copy to ~/.local/share/fonts/, copy 50-glowgrid.conf to
           ~/.config/fontconfig/conf.d/, then run: fc-cache -f
           The files name themselves "Ark Pixel 10px Prop latin" etc.; 50-glowgrid.conf
           maps the kit names (Ark Pixel 10, Ark Pixel 12, Fusion Pixel 8) onto them and
           draws every pixel face with hard pixels, no faked bold and no ligatures.

  Install the .otf files from ArkPixel/ (not the .woff2 subsets) and the .ttf files
  from Silkscreen/ and VT323/.

LICENSE
  All fonts are licensed under the SIL Open Font License 1.1 (OFL.txt in each
  folder): free to use in personal and commercial work, embed and bundle; you may
  not sell the fonts by themselves.
  Sources: github.com/TakWolf/ark-pixel-font (Ark Pixel, proportional Latin cuts),
  github.com/google/fonts (ofl/silkscreen, ofl/vt323).

  Hermes chat text (messages, composer)  Fusion Pixel 8  FusionPixel/   16 px
  (8px cut of the Ark Pixel family by the same author, github.com/TakWolf/fusion-pixel-font, OFL)
