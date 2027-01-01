#!/usr/bin/env python3
"""Seed local Virelai SQLite with 雨港纪事 demo data for marketing screenshots.

Close Virelai before running. Replaces any existing project named 雨港纪事.
"""

from __future__ import annotations

import json
import sqlite3
import sys
import uuid
from datetime import datetime, timezone
from pathlib import Path

DB = Path.home() / "AppData/Roaming/com.virelai.app/virelai.sqlite"
PROJECT_NAME = "雨港纪事"


def now_iso() -> str:
    return datetime.now(timezone.utc).replace(microsecond=0).isoformat().replace("+00:00", "Z")


def uid() -> str:
    return str(uuid.uuid4())


def word_count(text: str) -> int:
    return sum(1 for ch in text if not ch.isspace())


CHAPTERS = [
    (
        "雨夜归途",
        """巷口的灯灭了一盏。她把伞柄握紧，听得见雨点敲在铁皮棚上，像有人在远处催促。

旧港的水总是先淹过脚踝。林晚绕开积水最深处，鞋边还是湿了一圈。口袋里那张被雨水洇开的字条，字迹糊成一片灰。

「你还记得那封没有寄出的信吗？」

他没有立刻回答。风把纸页掀起一角——港务楼的灯还亮着，像一枚不肯熄的钉。

林晚抬头。值班看守的剪影在玻璃后挪了一下，又停住。她把伞往下压了压，继续往档案室的方向走。

雨夜规则写在墙上：过九点，外港闸门只进不出。她知道自己已经踩在边界上。""",
    ),
    (
        "旧信",
        """信封背面有一行被雨水洇开的字。她认出那是自己的笔迹——却想不起写过。

桌上摊开两页：一页是港口值班表，一页是空白。周澄说过，空白页往往比写满的更危险。

林晚把信放在灯下。水渍边缘浮出半个「澄」字，像有人中途停笔。

她没有在第二章与周澄照面。那晚他在港务楼等到九点，她在雨里绕路。两条线贴得很近，却没有交上。

「如果信从未寄出，」她低声说，「那它到底是写给谁的？」

窗外雷声滚过旧港区，像有人拖动铁柜。""",
    ),
    (
        "港口档案",
        """档案室的钟停在八点五十七。周澄把钥匙放回抽屉，指节还有墨痕。

「雨太大了。」他对空气说，像在对某个人排练。「我在港务楼等到九点，才敢穿过那条淹了一半的巷子。」

值班看守在门口清嗓子：「林晚小姐刚走。她问你昨晚回没回过档案室。」

周澄停住。「她还说了别的？」

「只问了信。」看守耸肩，「旧港的雨，总能把人问湿。」

柜顶那叠未归档的纸里，夹着一张空白信笺。周澄没有打开——他知道有些空白，是留给还没写完的人的。""",
    ),
]

TYPE_SCHEMAS = {
    "Character": '{"fields":[{"key":"aliases","label":"Aliases","type":"text"},{"key":"age","label":"Age","type":"text"},{"key":"occupation","label":"Occupation","type":"text"},{"key":"affiliation","label":"Affiliation","type":"text"},{"key":"appearance","label":"Appearance","type":"textarea"},{"key":"personality","label":"Personality","type":"textarea"}]}',
    "Location": '{"fields":[{"key":"region","label":"Region","type":"text"},{"key":"climate","label":"Climate","type":"text"},{"key":"scale","label":"Scale","type":"text"},{"key":"landmarks","label":"Landmarks","type":"textarea"},{"key":"atmosphere","label":"Atmosphere","type":"textarea"}]}',
    "Event": '{"fields":[{"key":"when","label":"When","type":"text"},{"key":"where","label":"Where","type":"text"},{"key":"participants","label":"Participants","type":"textarea"},{"key":"outcome","label":"Outcome","type":"textarea"},{"key":"ongoing","label":"Ongoing","type":"boolean"}]}',
    "Object": '{"fields":[{"key":"owner","label":"Owner","type":"text"},{"key":"origin","label":"Origin","type":"text"},{"key":"material","label":"Material","type":"text"},{"key":"powers","label":"Powers","type":"textarea"},{"key":"status","label":"Status","type":"text"}]}',
    "Organization": '{"fields":[{"key":"leader","label":"Leader","type":"text"},{"key":"headquarters","label":"Headquarters","type":"text"},{"key":"purpose","label":"Purpose","type":"textarea"},{"key":"members_note","label":"Members","type":"textarea"},{"key":"status","label":"Status","type":"text"}]}',
    "World Rule": '{"fields":[{"key":"domain","label":"Domain","type":"text"},{"key":"severity","label":"Severity","type":"text"},{"key":"exceptions","label":"Exceptions","type":"textarea"},{"key":"consequences","label":"Consequences","type":"textarea"},{"key":"publicly_known","label":"Publicly known","type":"boolean"}]}',
}

TYPE_DESC = {
    "Character": "A protagonist, supporting character, or other person.",
    "Location": "A city, region, building, or other place.",
    "Event": "A historical or ongoing event.",
    "Object": "An important item or artifact.",
    "Organization": "A faction, guild, institution, or other group.",
    "World Rule": "A rule governing the fictional world.",
}


def delete_project(conn: sqlite3.Connection, project_id: str) -> None:
    for table in [
        "manuscript_stage_chapters",
        "manuscript_stage_volumes",
        "manuscript_stages",
        "manuscript_project_state",
        "manuscript_branches",
        "relationships",
        "relationship_suggestions",
        "knowledge_entry_tags",
        "knowledge_entries",
        "knowledge_types",
        "tags",
        "chapters",
        "volumes",
        "media_assets",
        "simulation_messages",
        "simulation_participants",
        "simulation_scene_memories",
        "simulation_scene_memory_candidates",
        "simulation_scene_memory_extractions",
        "simulation_sessions",
        "writing_day_stats",
        "writing_focus_sessions",
        "projects",
    ]:
        try:
            if table == "projects":
                conn.execute("DELETE FROM projects WHERE id = ?", (project_id,))
            elif table.startswith("manuscript_stage_"):
                conn.execute(
                    f"""
                    DELETE FROM {table}
                    WHERE stage_id IN (
                      SELECT id FROM manuscript_stages WHERE project_id = ?
                    )
                    """,
                    (project_id,),
                )
            else:
                conn.execute(f"DELETE FROM {table} WHERE project_id = ?", (project_id,))
        except sqlite3.Error as exc:
            print(f"warn delete {table}: {exc}")


def main() -> int:
    if not DB.exists():
        print(f"DB not found: {DB}", file=sys.stderr)
        return 1

    conn = sqlite3.connect(str(DB), timeout=15)
    conn.execute("PRAGMA foreign_keys = ON")
    try:
        conn.execute("BEGIN IMMEDIATE")
    except sqlite3.OperationalError as exc:
        print(
            "Cannot lock database — close Virelai and retry.\n" + str(exc),
            file=sys.stderr,
        )
        return 2

    now = now_iso()
    existing = conn.execute(
        "SELECT id FROM projects WHERE name = ?", (PROJECT_NAME,)
    ).fetchone()
    if existing:
        print(f"Replacing existing project {PROJECT_NAME} ({existing[0]})")
        delete_project(conn, existing[0])

    project_id = uid()
    conn.execute(
        """
        INSERT INTO projects (id, name, description, status, created_at, updated_at, writing_format)
        VALUES (?, ?, ?, 'active', ?, ?, 'book')
        """,
        (project_id, PROJECT_NAME, "旧港雨夜与一封未寄出的信。", now, now),
    )

    front_id, body_id, back_id = uid(), uid(), uid()
    volumes = [
        (front_id, "前置", "front", 0),
        (body_id, "卷一 · 启程", "body", 1),
        (back_id, "后置", "back", 2),
    ]
    for vid, title, matter, order in volumes:
        conn.execute(
            """
            INSERT INTO volumes (id, project_id, title, description, sort_order, created_at, updated_at, matter)
            VALUES (?, ?, ?, '', ?, ?, ?, ?)
            """,
            (vid, project_id, title, order, now, now, matter),
        )

    chapter_rows: list[tuple[str, str, str, int]] = []
    for i, (title, content) in enumerate(CHAPTERS):
        cid = uid()
        body = content.strip() + "\n"
        wc = word_count(content)
        chapter_rows.append((cid, title, body, wc))
        conn.execute(
            """
            INSERT INTO chapters (
              id, project_id, volume_id, parent_id, title, content, sort_order,
              status, role, word_count, created_at, updated_at
            ) VALUES (?, ?, ?, NULL, ?, ?, ?, 'draft', NULL, ?, ?, ?)
            """,
            (cid, project_id, body_id, title, body, i, wc, now, now),
        )
    chapter_ids = {title: cid for cid, title, _, _ in chapter_rows}

    type_ids: dict[str, str] = {}
    for name in TYPE_SCHEMAS:
        tid = uid()
        type_ids[name] = tid
        conn.execute(
            """
            INSERT INTO knowledge_types (id, project_id, name, description, is_builtin, schema, created_at)
            VALUES (?, ?, ?, ?, 0, ?, ?)
            """,
            (tid, project_id, name, TYPE_DESC[name], TYPE_SCHEMAS[name], now),
        )

    def add_tag(name: str) -> str:
        row = conn.execute(
            "SELECT id FROM tags WHERE project_id = ? AND name = ?",
            (project_id, name),
        ).fetchone()
        if row:
            return row[0]
        tid = uid()
        conn.execute(
            "INSERT INTO tags (id, project_id, name, created_at) VALUES (?, ?, ?, ?)",
            (tid, project_id, name, now),
        )
        return tid

    def add_entry(type_name: str, name: str, summary: str, custom: dict, tags: list[str]) -> str:
        eid = uid()
        conn.execute(
            """
            INSERT INTO knowledge_entries (
              id, project_id, type_id, name, summary, content, custom_fields, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, '', ?, ?, ?)
            """,
            (
                eid,
                project_id,
                type_ids[type_name],
                name,
                summary,
                json.dumps(custom, ensure_ascii=False),
                now,
                now,
            ),
        )
        for tag in tags:
            conn.execute(
                """
                INSERT OR IGNORE INTO knowledge_entry_tags (entry_id, tag_id, project_id, created_at)
                VALUES (?, ?, ?, ?)
                """,
                (eid, add_tag(tag), project_id, now),
            )
        return eid

    entries = {
        "林晚": add_entry(
            "Character",
            "林晚",
            "冷静、记性好，习惯把线索写在旧笔记本上。正在追查一封「自己写过却不记得」的未寄出信件。常出入旧港区。",
            {
                "aliases": "晚姐（码头上的称呼）",
                "age": "二十七",
                "occupation": "港口调查员",
                "affiliation": "独立；常与港务楼档案室打交道",
                "appearance": "短发，深色雨衣，习惯把线索记在旧笔记本上",
                "personality": "冷静、记性好，不轻易相信「巧合」",
            },
            ["主角", "雨夜"],
        ),
        "周澄": add_entry(
            "Character",
            "周澄",
            "港务楼档案员。认识林晚。雨夜常在楼内等到闸门规则允许再离开。对「空白页」过敏般警惕。",
            {
                "aliases": "",
                "age": "三十一",
                "occupation": "档案员",
                "affiliation": "港务楼档案室",
                "appearance": "眼镜，袖口常有墨痕",
                "personality": "谨慎，说话慢，雨天会提早留在楼里",
            },
            ["配角", "档案"],
        ),
        "值班看守": add_entry(
            "Character",
            "值班看守",
            "少言。记得进出时间，不记得闲话。演示用 NPC。",
            {
                "aliases": "",
                "age": "",
                "occupation": "港务楼门岗",
                "affiliation": "港务楼",
                "appearance": "",
                "personality": "少言",
            },
            ["龙套"],
        ),
        "旧港区": add_entry(
            "Location",
            "旧港区",
            "故事主要户外场景。雨夜积水先淹脚踝，绕路会耽误时间。",
            {
                "region": "外港与内城之间的低洼带",
                "climate": "多雨，夜间易积水",
                "scale": "数条巷弄与铁皮棚区",
                "landmarks": "灭了一盏的巷口灯、铁皮棚、通向港务楼的淹水路",
                "atmosphere": "潮、铁味、脚步声容易被雨盖住",
            },
            [],
        ),
        "港务楼档案室": add_entry(
            "Location",
            "港务楼档案室",
            "周澄的工作地。保存值班表与未寄出的纸件。九点前后进出受雨夜规则影响。",
            {
                "region": "旧港区北侧港务楼三层",
                "climate": "",
                "scale": "",
                "landmarks": "停走的挂钟、未归档纸柜、玻璃门岗",
                "atmosphere": "干燥、纸尘、钟偶尔不准",
            },
            [],
        ),
        "雨夜规则": add_entry(
            "World Rule",
            "雨夜规则",
            "过九点，外港闸门只进不出。演示用「世界观硬规则」，方便 Agent / 演绎引用。",
            {
                "domain": "港口治安 / 通行",
                "severity": "高（违反可能被拦在闸外）",
                "exceptions": "持港务加急签的人员",
                "consequences": "过点后外港闸门只进不出，门外积水加深",
                "publicly_known": True,
            },
            [],
        ),
    }

    def rel(src_type: str, src: str, tgt_type: str, tgt: str, rtype: str, desc: str = "") -> None:
        conn.execute(
            """
            INSERT INTO relationships (
              id, project_id, source_type, source_id, target_type, target_id,
              relationship_type, description, created_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
            """,
            (uid(), project_id, src_type, src, tgt_type, tgt, rtype, desc, now),
        )

    rel("knowledge_entry", entries["林晚"], "knowledge_entry", entries["周澄"], "认识", "因档案查询相识")
    rel("knowledge_entry", entries["林晚"], "knowledge_entry", entries["旧港区"], "常去", "调查路线")
    rel("knowledge_entry", entries["周澄"], "knowledge_entry", entries["港务楼档案室"], "任职于", "")
    rel("knowledge_entry", entries["值班看守"], "knowledge_entry", entries["港务楼档案室"], "看守", "门岗")

    for ch_title, names in [
        ("雨夜归途", ["林晚", "旧港区", "雨夜规则"]),
        ("旧信", ["林晚", "周澄"]),
        ("港口档案", ["周澄", "港务楼档案室"]),
    ]:
        for name in names:
            rel("chapter", chapter_ids[ch_title], "knowledge_entry", entries[name], "关联", "")

    # Manuscript stages (for 大纲|阶段 screenshots)
    branch_id = uid()
    stage_id = uid()
    total_words = sum(wc for _, _, _, wc in chapter_rows)
    conn.execute(
        """
        INSERT INTO manuscript_branches (id, project_id, name, head_stage_id, is_primary, created_at)
        VALUES (?, ?, 'Main', NULL, 1, ?)
        """,
        (branch_id, project_id, now),
    )
    conn.execute(
        """
        INSERT INTO manuscript_stages (
          id, project_id, parent_id, merge_parent_id, branch_id, title,
          chapter_count, word_count, created_at
        ) VALUES (?, ?, NULL, NULL, ?, ?, ?, ?, ?)
        """,
        (stage_id, project_id, branch_id, "启程 · 三章定稿", len(chapter_rows), total_words, now),
    )
    conn.execute(
        "UPDATE manuscript_branches SET head_stage_id = ? WHERE id = ?",
        (stage_id, branch_id),
    )
    conn.execute(
        """
        INSERT INTO manuscript_project_state (project_id, active_branch_id, based_on_stage_id)
        VALUES (?, ?, ?)
        """,
        (project_id, branch_id, stage_id),
    )
    for vid, title, matter, order in volumes:
        conn.execute(
            """
            INSERT INTO manuscript_stage_volumes (stage_id, volume_id, title, description, matter, sort_order)
            VALUES (?, ?, ?, '', ?, ?)
            """,
            (stage_id, vid, title, matter, order),
        )
    for i, (cid, title, body, wc) in enumerate(chapter_rows):
        conn.execute(
            """
            INSERT INTO manuscript_stage_chapters (
              stage_id, chapter_id, volume_id, parent_id, title, content, sort_order,
              status, role, word_count, created_at, updated_at
            ) VALUES (?, ?, ?, NULL, ?, ?, ?, 'draft', NULL, ?, ?, ?)
            """,
            (stage_id, cid, body_id, title, body, i, wc, now, now),
        )

    # Optional fork stage for colorful timeline
    fork_branch = uid()
    fork_stage = uid()
    conn.execute(
        """
        INSERT INTO manuscript_branches (id, project_id, name, head_stage_id, is_primary, created_at)
        VALUES (?, ?, '试写 · 暗线结局', NULL, 0, ?)
        """,
        (fork_branch, project_id, now),
    )
    conn.execute(
        """
        INSERT INTO manuscript_stages (
          id, project_id, parent_id, merge_parent_id, branch_id, title,
          chapter_count, word_count, created_at
        ) VALUES (?, ?, ?, NULL, ?, ?, ?, ?, ?)
        """,
        (
            fork_stage,
            project_id,
            stage_id,
            fork_branch,
            "暗线试写",
            len(chapter_rows),
            total_words,
            now,
        ),
    )
    conn.execute(
        "UPDATE manuscript_branches SET head_stage_id = ? WHERE id = ?",
        (fork_stage, fork_branch),
    )
    for vid, title, matter, order in volumes:
        conn.execute(
            """
            INSERT INTO manuscript_stage_volumes (stage_id, volume_id, title, description, matter, sort_order)
            VALUES (?, ?, ?, '', ?, ?)
            """,
            (fork_stage, vid, title, matter, order),
        )
    for i, (cid, title, body, wc) in enumerate(chapter_rows):
        alt = body
        if title == "港口档案":
            alt = body.rstrip() + "\n\n（试写）雨停之后，看守没有再提信的事。\n"
        conn.execute(
            """
            INSERT INTO manuscript_stage_chapters (
              stage_id, chapter_id, volume_id, parent_id, title, content, sort_order,
              status, role, word_count, created_at, updated_at
            ) VALUES (?, ?, ?, NULL, ?, ?, ?, 'draft', NULL, ?, ?, ?)
            """,
            (fork_stage, cid, body_id, title, alt, i, word_count(alt), now, now),
        )

    conn.commit()
    print("OK seeded marketing demo")
    print(f"  project: {PROJECT_NAME}")
    print(f"  id:      {project_id}")
    print(f"  chapters: {', '.join(chapter_ids)}")
    print(f"  entries:  {', '.join(entries)}")
    print(f"  stages:   Main + 试写 · 暗线结局")
    print("Open Virelai → 写作 → 雨港纪事")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
