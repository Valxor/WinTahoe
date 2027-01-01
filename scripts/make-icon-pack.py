"""Makes assets/icons/mactahoe/app-icons.pack out of svg/ and names.txt (read by common/src/app_tile/bundle.rs).

  python -X utf8 scripts/make-icon-pack.py      needs Pillow, and Chrome or Edge to draw the SVG files

The file: "WTICONS1", the length of the list (u32, little endian), the list, the license, the PNG pictures one after the other.
A line of the list: the names of a program with | between them, a tab, where its picture starts in the file, a tab, its length.
"""
import io, os, subprocess, sys, tempfile
from pathlib import Path
from PIL import Image

HOME = Path(__file__).resolve().parent.parent / 'assets' / 'icons' / 'mactahoe'
CELL, COLUMNS, ROWS, SIZE = 300, 12, 12, 192  # drawn larger than kept: the theme leaves air around the square


def browser():
    for p in (r'Google\Chrome\Application\chrome.exe', r'Microsoft\Edge\Application\msedge.exe'):
        for root in ('ProgramFiles', 'ProgramFiles(x86)'):
            exe = Path(os.environ.get(root, '')) / p
            if exe.is_file():
                return exe
    sys.exit('needs Chrome or Edge')


def programs():
    out, seen = [], {}
    for line in (HOME / 'names.txt').read_text(encoding='utf-8').splitlines():
        if not line.strip() or line.startswith('#'):
            continue
        name, more = (s.strip() for s in line.split('=', 1))
        names = list(dict.fromkeys([name, name.replace('-', ' ')] + [m.strip().lower() for m in more.split(',') if m.strip()]))
        for n in names:
            if n in seen:
                sys.exit(f'{n}: of {seen[n]} and {name}')
            seen[n] = name
        out.append((name, names))
    return out


def drawn(names, tmp):
    """The pictures, from sheets that the browser takes a shot of."""
    exe, out = browser(), []
    for k in range(0, len(names), COLUMNS * ROWS):
        some = names[k:k + COLUMNS * ROWS]
        cells = ''.join(f'<img src="{(HOME / "svg" / (n + ".svg")).as_uri()}">' for n in some)
        page, shot = tmp / 'sheet.html', tmp / 'sheet.png'
        page.write_text(f'<!doctype html><meta charset=utf-8><style>body{{margin:0;width:{CELL * COLUMNS}px;font-size:0}}img{{width:{CELL}px;height:{CELL}px}}</style>{cells}', encoding='utf-8')
        subprocess.run([exe, '--headless=new', '--disable-gpu', '--hide-scrollbars', '--default-background-color=00000000', f'--user-data-dir={tmp / "profile"}',
                        '--host-resolver-rules=MAP * ~NOTFOUND', f'--window-size={CELL * COLUMNS},{CELL * ROWS}', f'--screenshot={shot}', page.as_uri()], capture_output=True, timeout=60, check=True)
        sheet = Image.open(shot).convert('RGBA')
        for i, n in enumerate(some):
            x, y = i % COLUMNS * CELL, i // COLUMNS * CELL
            one = sheet.crop((x, y, x + CELL, y + CELL))
            alpha = one.getchannel('A')
            box, faint = (alpha.point(lambda a: 255 * (a > least)).getbbox() for least in (216, 128))
            if box and faint[2] - faint[0] > box[2] - box[0] + 12:  # a ground that lets through: made solid, or it would be cut off
                ground = alpha.getpixel((faint[0] + 6, CELL // 2))
                alpha = alpha.point(lambda a: min(255, a * 255 // ground))
                one.putalpha(alpha)
                print(f'{n}: ground of {ground} made solid')
                box = alpha.point(lambda a: 255 * (a > 216)).getbbox()
            if not box:
                sys.exit(f'{n}: nothing drawn')
            cx, cy, half = (box[0] + box[2]) // 2, (box[1] + box[3]) // 2, (max(box[2] - box[0], box[3] - box[1]) + 7) // 2
            one = one.crop((cx - half, cy - half, cx + half, cy + half))  # a little of the soft edge stays
            out.append(one.resize((SIZE, SIZE), Image.LANCZOS) if one.width > SIZE else one)
        shot.unlink()
    return out


def main():
    all_of = programs()
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        pictures = drawn([n for n, _ in all_of], Path(tmp))
    blobs = []
    for p in pictures:
        b = io.BytesIO()
        p.save(b, 'PNG', optimize=True)
        blobs.append(b.getvalue())
    note = ('\nIcons of the MacTahoe theme by Vince Liuice, https://github.com/vinceliuice/MacTahoe-icon-theme\n'
            'Sources: assets/icons/mactahoe in https://github.com/Valxor/WinTahoe\n\n').encode() + (HOME / 'COPYING').read_bytes()
    width = 0
    while True:  # the list says where the pictures start, and how long it is depends on that
        at, lines = 12 + width + len(note), []
        for (_, names), b in zip(all_of, blobs):
            lines.append(f"{'|'.join(names)}\t{at}\t{len(b)}\n")
            at += len(b)
        text = ''.join(lines).encode()
        if len(text) == width:
            break
        width = len(text)
    (HOME / 'app-icons.pack').write_bytes(b'WTICONS1' + len(text).to_bytes(4, 'little') + text + note + b''.join(blobs))
    print(f'{len(blobs)} icons, {at} bytes')


main()
