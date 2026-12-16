#!/usr/bin/env python3
"""Turns Tabler Icons outline SVGs into the polylines of `crates/ui-egui/src/icons/tabler.rs`.

Usage: generate.py <dir with the outline *.svg files> <output .rs>

The SVGs come from the `@tabler/icons` package (MIT, Copyright (c) 2020-2026 Paweł Kuna),
`icons/outline/`. Each icon is a set of stroked paths on a 24-unit grid; the paths are flattened
to polylines here so the app draws them as vectors with no SVG reader. `ICONS` maps DeckCraft's
`Icon` variants to Tabler names; a variant left out keeps DeckCraft's own drawing.
"""
import math
import re
import sys
from pathlib import Path

VERSION = "3.52.0"

ICONS = {
    # Clipboard and slides
    "Paste": "clipboard", "Cut": "scissors", "Copy": "copy", "FormatPainter": "paint",
    "NewSlide": "square-plus", "Layout": "layout", "ResetSlide": "restore", "Section": "section",
    "DuplicateSlide": "copy-plus", "DeleteSlide": "trash", "HideSlide": "eye-off", "Slide": "presentation",
    # Font
    "FontGrow": "text-increase", "FontShrink": "text-decrease", "ClearFormatting": "clear-formatting",
    "Bold": "bold", "Italic": "italic", "Underline": "underline", "Strikethrough": "strikethrough",
    "Superscript": "superscript", "Subscript": "subscript", "CharSpacing": "letter-spacing",
    "ChangeCase": "letter-case", "Highlight": "highlight", "FontColor": "letter-a", "TextShadow": "shadow",
    # Paragraph
    "Bullets": "list", "Numbering": "list-numbers", "DecreaseIndent": "indent-decrease",
    "IncreaseIndent": "indent-increase", "LineSpacing": "line-height", "Columns": "columns",
    "AlignLeft": "align-left", "AlignCenter": "align-center", "AlignRight": "align-right",
    "Justify": "align-left-justified", "TextDirection": "text-direction-ltr", "AlignText": "align-box-center-middle",
    "ConvertSmartArt": "sitemap",
    # Drawing
    "Shapes": "triangle-square-circle", "Arrange": "stack-2", "QuickStyles": "color-swatch",
    "ShapeFill": "bucket-droplet", "ShapeOutline": "pencil", "ShapeEffects": "wand",
    "TextFill": "text-color", "TextOutline": "text-outline", "TextEffects": "sparkles",
    "EditShape": "vector-bezier-2", "MergeShapes": "layers-union",
    # Insert
    "Table": "table", "Picture": "photo", "Screenshot": "screenshot", "Icons": "icons", "Models3d": "cube",
    "SmartArt": "hierarchy-3", "Chart": "chart-bar", "Zoom": "zoom-in-area", "Link": "link", "Action": "hand-click",
    "Comment": "message", "TextBox": "text-recognition", "HeaderFooter": "layout-navbar", "WordArt": "typography",
    "DateTime": "calendar-time", "SlideNumber": "hash", "Object": "box", "Equation": "math-function",
    "Symbol": "omega", "Video": "movie", "Audio": "music", "ScreenRecording": "screen-share", "Cameo": "user-screen",
    # Draw
    "Pen": "ballpen", "Pencil": "pencil", "HighlighterPen": "highlight", "Eraser": "eraser", "LassoSelect": "lasso",
    "InkToShape": "shape", "InkToText": "writing", "InkToMath": "math-symbols", "Ruler": "ruler-2",
    # Design
    "Themes": "template", "Variants": "versions", "Colors": "palette", "Fonts": "typography",
    "BackgroundStyles": "background", "SlideSize": "aspect-ratio", "FormatBackground": "brush", "DesignIdeas": "bulb",
    # Transitions and animations
    "Preview": "live-view", "EffectOptions": "adjustments", "Sound": "volume", "Duration": "clock",
    "ApplyToAll": "copy-check", "AnimEntrance": "transition-right", "AnimEmphasis": "star", "AnimExit": "logout",
    "AnimPath": "route", "AnimationPane": "layout-sidebar-right", "Trigger": "bolt", "AnimationPainter": "brush",
    "AddAnimation": "playlist-add",
    # Slide show
    "PlayFromStart": "player-play", "PlayFromCurrent": "player-skip-forward", "PresenterView": "device-desktop",
    "CustomShow": "list-details", "SetUpShow": "adjustments-horizontal", "RehearseTimings": "clock-play",
    "Record": "player-record", "Subtitles": "badge-cc", "Coach": "school",
    # Review
    "Spelling": "text-spellcheck", "Thesaurus": "vocabulary", "Accessibility": "accessible", "Translate": "language",
    "Language": "world", "NewComment": "message-plus", "DeleteComment": "message-x", "PrevComment": "message-up",
    "NextComment": "message-down", "ShowComments": "messages", "Compare": "git-compare", "ReadOnly": "lock",
    # View
    "ViewNormal": "layout-sidebar", "ViewOutline": "list-tree", "ViewSorter": "layout-grid", "ViewNotesPage": "notes",
    "ViewReading": "book", "SlideMaster": "template", "HandoutMaster": "layout-board", "NotesMaster": "notebook",
    "Gridlines": "grid-4x4", "Guides": "border-inner", "Notes": "note", "ZoomGlass": "zoom", "FitToWindow": "arrows-maximize",
    "Grayscale": "contrast", "NewWindow": "app-window", "Macros": "code",
    # Arrange
    "BringForward": "stack-forward", "SendBackward": "stack-backward", "BringToFront": "stack-front",
    "SendToBack": "stack-back", "Group": "container", "Ungroup": "container-off", "AlignObjects": "layout-align-left",
    "AlignObjLeft": "layout-align-left", "AlignObjCenter": "layout-align-center", "AlignObjRight": "layout-align-right",
    "AlignObjTop": "layout-align-top", "AlignObjMiddle": "layout-align-middle", "AlignObjBottom": "layout-align-bottom",
    "DistributeH": "layout-distribute-vertical", "DistributeV": "layout-distribute-horizontal",
    "RotateLeft": "rotate-2", "RotateRight": "rotate-clockwise-2", "FlipH": "flip-vertical", "FlipV": "flip-horizontal",
    "SelectionPane": "list-details", "Rotate": "rotate",
    # Picture
    "Crop": "crop", "Corrections": "sun", "ColorAdjust": "color-filter", "ArtisticEffects": "brush",
    "Transparency": "droplet-half-2", "CompressPictures": "arrows-minimize", "ChangePicture": "photo-edit",
    "ResetPicture": "restore", "RemoveBackground": "photo-scan", "AltText": "alt",
    # Table
    "InsertAbove": "row-insert-top", "InsertBelow": "row-insert-bottom", "InsertLeft": "column-insert-left",
    "InsertRight": "column-insert-right", "DeleteTable": "table-minus", "MergeCells": "arrows-join-2",
    "SplitCells": "arrows-split-2", "Borders": "border-all", "Shading": "bucket",
    # Chart
    "ChartElements": "chart-infographic", "ChartStyles": "chart-area", "SwitchRowCol": "switch-horizontal",
    "EditData": "table-options", "ChangeChartType": "chart-pie",
    # Media
    "Play": "player-play", "Pause": "player-pause", "Stop": "player-stop", "TrimMedia": "cut", "Volume": "volume",
    "Loop": "repeat", "Bookmark": "bookmark",
    # Window chrome
    "Home": "home", "Save": "device-floppy", "Undo": "arrow-back-up", "Redo": "arrow-forward-up", "More": "dots",
    "Search": "search", "Share": "share-2", "CommentsBubble": "message", "File": "file", "Folder": "folder",
    "Export": "file-export", "Print": "printer", "Settings": "settings", "Help": "help", "Info": "info-circle",
    "Warning": "alert-triangle", "Lock": "lock", "Unlock": "lock-open", "Eye": "eye", "EyeOff": "eye-off", "Close": "x",
    "Check": "check", "Plus": "plus", "Minus": "minus", "ChevronDown": "chevron-down", "ChevronUp": "chevron-up",
    "ChevronLeft": "chevron-left", "ChevronRight": "chevron-right", "DragHandle": "grip-vertical", "Star": "star",
    "Image": "photo", "Sparkle": "sun", "Palette": "moon", "Grid": "layout-grid", "List": "list",
    "Collapse": "layout-navbar-collapse", "Expand": "layout-navbar-expand", "Pin": "pin",
    # File tab
    "BackCircle": "circle-arrow-left", "SaveAs": "file-pencil", "Account": "user-circle", "Recent": "history",
    "NewFile": "file-plus", "OpenFolder": "folder-open",
    # Status bar
    "NotesSmall": "note", "CommentsSmall": "message", "ViewNormalSmall": "layout-sidebar",
    "ViewSorterSmall": "layout-grid", "ViewReadingSmall": "book", "ViewShowSmall": "presentation",
    "FitSmall": "arrows-maximize", "ZoomIn": "plus", "ZoomOut": "minus",
}

NUMBER = re.compile(r"[-+]?(?:\d*\.\d+|\d+\.?)(?:[eE][-+]?\d+)?")


class Reader:
    """Reads path data: commands, numbers, and the single-character flags of arcs."""

    def __init__(self, d):
        self.d, self.i = d, 0

    def skip(self):
        while self.i < len(self.d) and self.d[self.i] in " ,\t\r\n":
            self.i += 1

    def command(self):
        self.skip()
        if self.i < len(self.d) and self.d[self.i].isalpha():
            self.i += 1
            return self.d[self.i - 1]
        return None

    def more(self):
        self.skip()
        return self.i < len(self.d) and not self.d[self.i].isalpha()

    def number(self):
        self.skip()
        m = NUMBER.match(self.d, self.i)
        if not m:
            raise ValueError(f"number expected at {self.i} in {self.d!r}")
        self.i = m.end()
        return float(m.group())

    def flag(self):
        self.skip()
        c = self.d[self.i]
        if c not in "01":
            raise ValueError(f"flag expected at {self.i} in {self.d!r}")
        self.i += 1
        return c == "1"


def cubic(p0, p1, p2, p3, n=12):
    out = []
    for k in range(1, n + 1):
        t = k / n
        a, b, c, d = (1 - t) ** 3, 3 * (1 - t) ** 2 * t, 3 * (1 - t) * t * t, t ** 3
        out.append((a * p0[0] + b * p1[0] + c * p2[0] + d * p3[0], a * p0[1] + b * p1[1] + c * p2[1] + d * p3[1]))
    return out


def arc(p0, rx, ry, rot, large, sweep, p1):
    """An elliptical arc as points (SVG implementation notes, F.6.5)."""
    if rx == 0 or ry == 0 or p0 == p1:
        return [p1]
    rx, ry, phi = abs(rx), abs(ry), math.radians(rot)
    cp, sp = math.cos(phi), math.sin(phi)
    dx, dy = (p0[0] - p1[0]) / 2, (p0[1] - p1[1]) / 2
    x1, y1 = cp * dx + sp * dy, -sp * dx + cp * dy
    lam = x1 * x1 / (rx * rx) + y1 * y1 / (ry * ry)
    if lam > 1:
        rx, ry = rx * math.sqrt(lam), ry * math.sqrt(lam)
    num = rx * rx * ry * ry - rx * rx * y1 * y1 - ry * ry * x1 * x1
    den = rx * rx * y1 * y1 + ry * ry * x1 * x1
    co = math.sqrt(max(0.0, num / den)) * (-1 if large == sweep else 1)
    cx1, cy1 = co * rx * y1 / ry, -co * ry * x1 / rx
    cx, cy = cp * cx1 - sp * cy1 + (p0[0] + p1[0]) / 2, sp * cx1 + cp * cy1 + (p0[1] + p1[1]) / 2
    a0 = math.atan2((y1 - cy1) / ry, (x1 - cx1) / rx)
    a1 = math.atan2((-y1 - cy1) / ry, (-x1 - cx1) / rx)
    da = a1 - a0
    if sweep and da < 0:
        da += 2 * math.pi
    elif not sweep and da > 0:
        da -= 2 * math.pi
    # A step of at most 12 degrees keeps a 24-unit icon round at four times its size.
    n = max(2, math.ceil(abs(da) / math.radians(12)))
    out = []
    for k in range(1, n + 1):
        a = a0 + da * k / n
        x, y = rx * math.cos(a), ry * math.sin(a)
        out.append((cp * x - sp * y + cx, sp * x + cp * y + cy))
    out[-1] = p1
    return out


def flatten(d):
    """The subpaths of path data `d` as lists of points."""
    r, subpaths, cur = Reader(d), [], []
    pos = start = (0.0, 0.0)
    last_ctrl, last_cmd = None, ""
    cmd = r.command()
    while cmd:
        rel = cmd.islower()
        op = cmd.upper()

        def point():
            x, y = r.number(), r.number()
            return (pos[0] + x, pos[1] + y) if rel else (x, y)

        first = True
        while first or r.more():
            first = False
            if op == "M":
                if cur:
                    subpaths.append(cur)
                pos = start = point()
                cur = [pos]
                op = "L"  # further pairs are line-tos
            elif op == "L":
                pos = point()
                cur.append(pos)
            elif op == "H":
                x = r.number()
                pos = (pos[0] + x if rel else x, pos[1])
                cur.append(pos)
            elif op == "V":
                y = r.number()
                pos = (pos[0], pos[1] + y if rel else y)
                cur.append(pos)
            elif op in "CS":
                if op == "C":
                    c1 = point()
                else:
                    c1 = (2 * pos[0] - last_ctrl[0], 2 * pos[1] - last_ctrl[1]) if last_cmd in "CS" and last_ctrl else pos
                c2, end = point(), point()
                cur.extend(cubic(pos, c1, c2, end))
                pos, last_ctrl = end, c2
            elif op in "QT":
                if op == "Q":
                    q = point()
                else:
                    q = (2 * pos[0] - last_ctrl[0], 2 * pos[1] - last_ctrl[1]) if last_cmd in "QT" and last_ctrl else pos
                end = point()
                c1 = (pos[0] + 2 / 3 * (q[0] - pos[0]), pos[1] + 2 / 3 * (q[1] - pos[1]))
                c2 = (end[0] + 2 / 3 * (q[0] - end[0]), end[1] + 2 / 3 * (q[1] - end[1]))
                cur.extend(cubic(pos, c1, c2, end))
                pos, last_ctrl = end, q
            elif op == "A":
                rx, ry, rot = r.number(), r.number(), r.number()
                large, sweep = r.flag(), r.flag()
                end = point()
                cur.extend(arc(pos, rx, ry, rot, large, sweep, end))
                pos = end
            elif op == "Z":
                cur.append(start)
                pos = start
                break
            else:
                raise ValueError(f"unsupported path command {cmd!r}")
            last_cmd = op
        cmd = r.command()
    if cur:
        subpaths.append(cur)
    return subpaths


def icon_lines(svg):
    """The strokes of an icon, and those of them that are also filled (`fill="currentColor"`)."""
    lines, filled = [], []
    for tag in re.findall(r"<path\b[^>]*>", svg):
        if 'stroke="none"' in tag:
            continue  # the 24x24 bounding box
        fill = re.search(r'\bfill="([^"]*)"', tag)
        if (fill and fill.group(1) != "currentColor") or "stroke-width=" in tag:
            raise ValueError(f"a path with its own fill colour or stroke width: {tag}")
        d = re.search(r'\bd="([^"]*)"', tag)
        for sub in flatten(d.group(1)):
            pts = []
            for x, y in sub:
                p = (round(x, 2), round(y, 2))
                if not pts or pts[-1] != p:
                    pts.append(p)
            if len(sub) > 1 and len(pts) == 1:
                pts.append(pts[0])  # a dot: a line of no length with round caps
            lines.append(pts)
            if fill and len(pts) > 2:
                filled.append(pts)
    return lines, filled


def num(v):
    s = f"{v:.2f}".rstrip("0").rstrip(".")
    return (s if s not in ("-0", "") else "0") + ("" if "." in s else ".0")


def main():
    src, out = Path(sys.argv[1]), Path(sys.argv[2])
    names = sorted(set(ICONS.values()))
    w = [
        f"//! Tabler Icons {VERSION} outline icons as polylines on a 24-unit grid.",
        "//!",
        "//! Generated by `tools/tabler-icons/generate.py`; do not edit. Tabler Icons is MIT licensed,",
        "//! Copyright (c) 2020-2026 Paweł Kuna (see `tools/tabler-icons/LICENSE` and ATTRIBUTION.md).",
        "",
        "use super::Icon;",
        "",
        "/// The strokes of one icon: each a polyline, closed when it ends where it starts.",
        "pub(super) type Strokes = &'static [&'static [[f32; 2]]];",
        "",
        "/// The Tabler drawing for `icon`, when it has one.",
        "// Every variant may have one, and then the fallback arm is not reached.",
        "#[allow(unreachable_patterns)]",
        "pub(super) fn strokes(icon: Icon) -> Option<Strokes> {",
        "    Some(match icon {",
    ]
    for variant, name in ICONS.items():
        w.append(f"        Icon::{variant} => {name.upper().replace('-', '_')},")
    w += ["        _ => return None,", "    })", "}", ""]
    drawings = {name: icon_lines((src / f"{name}.svg").read_text()) for name in names}
    w += [
        "/// The strokes of `icon` that are also filled: a solid part of the drawing (the layer a stacking",
        "/// icon moves, a dot).",
        "pub(super) fn fills(icon: Icon) -> Strokes {",
        "    match icon {",
    ]
    for variant, name in ICONS.items():
        if drawings[name][1]:
            w.append(f"        Icon::{variant} => {name.upper().replace('-', '_')}_FILL,")
    w += ["        _ => &[],", "    }", "}", ""]

    def table(const, lines):
        w.append(f"const {const}: Strokes = &[")
        for pts in lines:
            w.append("    &[" + ", ".join(f"[{num(x)}, {num(y)}]" for x, y in pts) + "],")
        w.append("];")

    for name in names:
        lines, filled = drawings[name]
        table(name.upper().replace("-", "_"), lines)
        if filled:
            table(name.upper().replace("-", "_") + "_FILL", filled)
    out.write_text("\n".join(w) + "\n")
    print(f"{len(ICONS)} icons, {len(names)} drawings -> {out}")


if __name__ == "__main__":
    main()
