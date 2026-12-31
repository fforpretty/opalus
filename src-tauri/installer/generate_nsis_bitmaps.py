"""Generate NSIS sidebar/header BMPs from the Virelai brand mark."""

from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
MARK = ROOT / "assets" / "brand" / "virelai-mark.png"
OUT = Path(__file__).resolve().parent
CREAM = (243, 235, 224)  # #F3EBE0


def fit_on_canvas(
    size: tuple[int, int],
    mark_max: tuple[int, int],
    mark_img: Image.Image,
) -> Image.Image:
    canvas = Image.new("RGB", size, CREAM)
    mw, mh = mark_max
    ratio = min(mw / mark_img.width, mh / mark_img.height)
    nw = max(1, int(mark_img.width * ratio))
    nh = max(1, int(mark_img.height * ratio))
    resized = mark_img.resize((nw, nh), Image.Resampling.LANCZOS)
    x = (size[0] - nw) // 2
    y = (size[1] - nh) // 2
    canvas.paste(resized, (x, y), resized)
    return canvas


def main() -> None:
    mark = Image.open(MARK).convert("RGBA")
    sidebar = fit_on_canvas((164, 314), (120, 120), mark)
    header = fit_on_canvas((150, 57), (44, 44), mark)
    sidebar_path = OUT / "sidebar.bmp"
    header_path = OUT / "header.bmp"
    sidebar.save(sidebar_path, format="BMP")
    header.save(header_path, format="BMP")
    print(f"wrote {sidebar_path} ({sidebar_path.stat().st_size} bytes)")
    print(f"wrote {header_path} ({header_path.stat().st_size} bytes)")


if __name__ == "__main__":
    main()
