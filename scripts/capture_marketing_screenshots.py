#!/usr/bin/env python3
"""Launch Virelai (if needed) and capture marketing PNGs into site/media/screenshots/.

Matches the app window by exact title \"Virelai\" only (never Cursor/IDE titles).
Requires: pip install uiautomation pillow
Demo project expected: 雨港纪事 (see docs/marketing/demo-data/SETUP.md).
"""

from __future__ import annotations

import subprocess
import sys
import time
from pathlib import Path

import uiautomation as auto
from PIL import ImageGrab

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "site" / "media" / "screenshots"
EXE_CANDIDATES = [
    Path(
        r"C:\Users\Administrator\AppData\Local\Temp\cursor-sandbox-cache"
        r"\8cc84d534fa9c142a9bc4fd48e0e592a\cargo-target\release\virelai.exe"
    ),
    ROOT / "src-tauri" / "target" / "release" / "virelai.exe",
]
WIN_W, WIN_H = 1680, 1050


def find_exe() -> Path:
    for p in EXE_CANDIDATES:
        if p.exists():
            return p
    raise FileNotFoundError("virelai.exe not found — build or install first")


def find_window(timeout: float = 45.0) -> auto.WindowControl:
    deadline = time.time() + timeout
    while time.time() < deadline:
        for child in auto.GetRootControl().GetChildren():
            try:
                name = (child.Name or "").strip()
            except Exception:
                continue
            if name == "Virelai":
                return child
        time.sleep(0.4)
    raise TimeoutError("Virelai window not found")


def ensure_app() -> auto.WindowControl:
    try:
        return find_window(timeout=3)
    except TimeoutError:
        exe = find_exe()
        print(f"Starting {exe}")
        subprocess.Popen([str(exe)], cwd=str(exe.parent))
        return find_window(timeout=60)


def activate(win: auto.WindowControl) -> None:
    try:
        if win.IsMinimize():
            win.Restore()
    except Exception:
        pass
    win.SetActive()
    win.SetTopmost(True)
    time.sleep(0.12)
    win.SetTopmost(False)
    try:
        win.MoveWindow(40, 40, WIN_W, WIN_H)
    except Exception:
        pass
    time.sleep(0.35)


def shot(win: auto.WindowControl, path: Path) -> None:
    activate(win)
    rect = win.BoundingRectangle
    left, top, right, bottom = rect.left, rect.top, rect.right, rect.bottom
    if right - left < 100 or bottom - top < 100:
        raise RuntimeError(f"bad window rect for {path.name}: {rect}")
    img = ImageGrab.grab(bbox=(left, top, right, bottom), all_screens=True)
    if img.size[0] < 50 or img.size[1] < 50:
        raise RuntimeError(f"empty grab for {path.name}: {img.size}")
    path.parent.mkdir(parents=True, exist_ok=True)
    img.save(path, "PNG")
    print(f"saved {path.name} ({img.size[0]}x{img.size[1]})")


def _invoke(ctrl) -> bool:
    try:
        ctrl.GetLegacyIAccessiblePattern().DoDefaultAction()
    except Exception:
        try:
            ctrl.Click(simulateMove=False)
        except Exception:
            try:
                ctrl.GetInvokePattern().Invoke()
            except Exception as exc:
                print(f"  ! invoke failed: {exc}")
                return False
    time.sleep(0.85)
    return True


def click_exact(win: auto.WindowControl, name: str, timeout: float = 8.0) -> bool:
    deadline = time.time() + timeout
    while time.time() < deadline:
        ctrl = auto.Control(searchFromControl=win, Name=name)
        if ctrl.Exists(0.2, 0.1):
            print(f"  → {name}")
            return _invoke(ctrl)
        time.sleep(0.2)
    print(f"  ! not found: {name}")
    return False


def click_any(win: auto.WindowControl, names: list[str], timeout: float = 5.0) -> bool:
    for name in names:
        if click_exact(win, name, timeout=timeout):
            return True
    return False


def find_startswith(
    root,
    prefix: str,
    types: tuple[str, ...] = ("ButtonControl", "ListItemControl"),
):
    found = []

    def walk(ctrl, depth=0):
        if depth > 24 or found:
            return
        try:
            n = ctrl.Name or ""
            t = ctrl.ControlTypeName
        except Exception:
            return
        if t in types and n.startswith(prefix):
            found.append(ctrl)
            return
        try:
            for ch in ctrl.GetChildren():
                walk(ch, depth + 1)
                if found:
                    return
        except Exception:
            return

    walk(root)
    return found[0] if found else None


def ensure_panels(win: auto.WindowControl) -> None:
    click_exact(win, "显示导航", timeout=1.0)
    click_exact(win, "显示 Agent", timeout=1.0)


def widen_agent(win: auto.WindowControl) -> None:
    thumb = auto.ThumbControl(searchFromControl=win, Name="调整 Agent 面板宽度")
    if not thumb.Exists(0.6, 0.1):
        return
    r = thumb.BoundingRectangle
    if r.left > 1250:
        auto.DragDrop(r.xcenter(), r.ycenter(), 1220, r.ycenter(), moveSpeed=2, waitTime=0.2)
        print("  → widened Agent")
        time.sleep(0.35)


def open_project_workspace(win: auto.WindowControl, section: str) -> None:
    click_exact(win, section, timeout=5)
    time.sleep(0.4)
    if auto.Control(searchFromControl=win, Name="返回项目列表").Exists(0.3, 0.1):
        return
    click_exact(win, "打开", timeout=4)
    time.sleep(0.8)


def open_chapter(win: auto.WindowControl) -> None:
    for title in ("雨夜归途", "港口档案", "旧信"):
        if click_exact(win, title, timeout=2.5):
            time.sleep(0.7)
            return
    print("  ! no chapter opened")


def open_knowledge_entry(win: auto.WindowControl) -> None:
    open_project_workspace(win, "知识库")
    btn = find_startswith(win, "林晚 ")
    if btn is None:
        btn = find_startswith(win, "林晚")
    if btn is not None:
        print(f"  → {btn.Name[:50]}")
        _invoke(btn)
        time.sleep(0.7)
        return
    print("  ! no knowledge entry opened")


def ensure_simulation_session(win: auto.WindowControl) -> None:
    open_project_workspace(win, "演绎 BETA")
    if not auto.Control(searchFromControl=win, Name="返回项目列表").Exists(0.3, 0.1):
        click_any(win, ["演绎 BETA", "演绎"], timeout=4)
        open_project_workspace(win, "演绎 BETA")

    sess = find_startswith(win, "雨夜档案室")
    if sess is not None:
        print(f"  → session {sess.Name[:40]}")
        _invoke(sess)
        return

    if not click_exact(win, "新建会话", timeout=4):
        return
    time.sleep(0.6)
    dlg = auto.WindowControl(Name="新建演绎会话")
    if not dlg.Exists(1.0, 0.1):
        print("  ! new-session dialog missing")
        return
    title = auto.EditControl(searchFromControl=dlg, Name="标题")
    if title.Exists(0.5, 0.1):
        try:
            title.GetValuePattern().SetValue("雨夜档案室")
        except Exception:
            title.Click(simulateMove=False)
            auto.SendKeys("{Ctrl}a雨夜档案室")
    create = auto.ButtonControl(searchFromControl=dlg, Name="创建")
    if create.Exists(0.5, 0.1):
        _invoke(create)
    time.sleep(1.0)

    # Add 林晚 to cast if empty
    if find_startswith(win, "林晚") is None and click_exact(win, "添加角色", timeout=3):
        time.sleep(0.6)
        pick = find_startswith(auto.GetRootControl(), "林晚 Character") or find_startswith(
            auto.GetRootControl(), "林晚"
        )
        if pick is not None:
            print(f"  → cast {pick.Name[:40]}")
            _invoke(pick)
            time.sleep(0.6)


def main() -> int:
    OUT.mkdir(parents=True, exist_ok=True)
    win = ensure_app()
    activate(win)
    print("Window:", repr(win.Name))
    ensure_panels(win)

    open_project_workspace(win, "写作")
    open_chapter(win)
    ensure_panels(win)
    widen_agent(win)
    shot(win, OUT / "01-writing.png")

    open_knowledge_entry(win)
    widen_agent(win)
    shot(win, OUT / "02-knowledge.png")

    open_project_workspace(win, "写作")
    open_chapter(win)
    ensure_panels(win)
    widen_agent(win)
    click_exact(win, "向 AI 提问", timeout=3)
    shot(win, OUT / "03-agent.png")

    ensure_simulation_session(win)
    time.sleep(0.5)
    shot(win, OUT / "04-simulation.png")

    click_exact(win, "设置", timeout=5)
    time.sleep(0.6)
    click_any(win, ["数据", "Data"], timeout=4)
    time.sleep(0.8)
    shot(win, OUT / "05-backup.png")

    print("Done →", OUT)
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except Exception as exc:
        print("ERROR:", exc, file=sys.stderr)
        raise
