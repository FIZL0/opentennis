"""T165: opentennis's agent-lab adapter (github.com/FIZL0/agent-lab): the Roster lab.

The page (web/lab/) runs the game's real character select from the browser build (web/pkg, made by tools/web.sh or
tools/lab/build.sh), with no disc: placeholder cards with names stand in for the faces and the 3D preview. The lab
serves the page; this adapter answers its other requests from the checkout, never from a disc or the network:

- /pkg/hst.js, /pkg/hst_bg.wasm: the browser build;
- /letters.png: our own font's letter sheet (crates/hst/assets/fonts/letters-k2.bin's first level), /font.ttf the
  font itself (OFL) for the placeholder cards' names;
- /lab-config: the example data, how the select starts (example.json).

    cd <agent-lab checkout> && python3 -m lab --adapter <opentennis>/tools/lab
"""
from __future__ import annotations

import json
from pathlib import Path

from lab.adapter import Adapter, Answer, Request

HERE = Path(__file__).resolve().parent

# the browser build's files the page loads, and their types
PKG = {'hst.js': 'application/javascript; charset=utf-8', 'hst_bg.wasm': 'application/wasm'}
# the paths the lab chat's agent may change: the select's code and the page
CODE = ['crates/hst/src/play/main_menu/roster.rs', 'crates/hst/src/play/main_menu/roster',
        'crates/hst/src/play/main_menu/com_join.rs', 'crates/hst/src/play/main_menu/com_cursor.rs',
        'crates/hst/src/play/main_menu/previews.rs', 'web/lab', 'tools/lab']


def letters_png(sheet: Path) -> bytes:
    """The baked letter sheet's first level: a grey-and-alpha PNG after its length (u32, little-endian)."""
    data = sheet.read_bytes()
    n = int.from_bytes(data[:4], 'little')
    return data[4:4 + n]


class Opentennis(Adapter):
    name = 'opentennis roster'

    def __init__(self, root: Path):
        super().__init__(example=HERE / 'example.json')
        self.point(root)

    def point(self, root) -> None:
        """Show the page, build and letters of this checkout (a lab chat's worktree)."""
        self.root = Path(root).resolve()
        self.page_dir = self.root / 'web' / 'lab'

    def chat_root(self) -> Path:
        return self.root

    def chat_paths(self) -> list[str]:
        return CODE

    def chat_brief(self) -> str:
        return ('You change opentennis\'s character select (the roster) in this checkout: its Rust code is '
                'crates/hst/src/play/main_menu/roster.rs and roster/ (the lab\'s own entry is roster/lab.rs), the '
                'page web/lab/. After a Rust change run tools/lab/build.sh (a few minutes); the page reloads by itself '
                'when the build lands. Check with tools/check.sh -p hst roster. Read AGENT.md first.')

    def watch(self) -> list[Path]:
        # the page's files, and the build: a rebuild reloads the page
        files = super().watch()
        return files + [p for p in (self.root / 'web' / 'pkg' / f for f in PKG) if p.is_file()]

    def answer(self, request: Request) -> Answer | None:
        if request.method != 'GET':
            return None
        if request.path.startswith('/pkg/'):
            name = request.path[len('/pkg/'):]
            file = self.root / 'web' / 'pkg' / name
            if name not in PKG:
                return None
            if not file.is_file():
                return Answer.of_text('no browser build yet: run tools/lab/build.sh (or tools/web.sh)', 404)
            return Answer(200, PKG[name], file.read_bytes())
        if request.path == '/letters.png':
            return Answer(200, 'image/png', letters_png(self.root / 'crates' / 'hst' / 'assets' / 'fonts' / 'letters-k2.bin'))
        if request.path == '/font.ttf':
            return Answer(200, 'font/ttf', (self.root / 'crates' / 'hst' / 'assets' / 'fonts' / 'MPLUSRounded1c-Bold.ttf').read_bytes())
        if request.path == '/lab-config':
            return Answer.of_json(self.example())
        return None


ADAPTER = Opentennis(HERE.parent.parent)

if __name__ == '__main__':
    print(json.dumps(ADAPTER.example()))
