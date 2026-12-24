#!/usr/bin/env python3
"""Aura Blender MCP server & launcher (`blender mcp`).

When invoked as `blender mcp` (or directly as `zeroframe-blender`), speaks
stdio JSON-RPC 2.0 MCP: drives headless Blender (`blender --background`) to
run Python inside Blender, summarize .blend scenes, and render thumbnails —
no GUI needed. If invoked with other CLI flags, delegates to an installed
Blender binary if present.
"""
import glob
import json
import os
import shutil
import subprocess
import sys

HOME = os.path.expanduser("~")
if not os.path.exists(HOME):
    HOME = "/home/dusan"

MAX_OUTPUT_CHARS = 8000
DEFAULT_TIMEOUT = 60
MAX_TIMEOUT = 600


def _find_blender():
    """Locate a Blender binary: PATH first, then common Windows installs."""
    found = shutil.which("blender")
    if found:
        return found
    patterns = [
        os.path.join(HOME, "Downloads", "blender*", "blender"),
        "/opt/blender/blender",
        "/usr/bin/blender",
        "/snap/bin/blender",
        "C:/Program Files/Blender Foundation/Blender/*/blender.exe",
        os.path.join(HOME, "AppData", "Local", "Programs", "Blender Foundation",
                     "Blender", "*", "blender.exe"),
    ]
    for pat in patterns:
        hits = sorted(glob.glob(pat))
        if hits:
            return hits[-1]  # newest version when globbing versioned dirs
    return None


def _run_blender(args, timeout_s):
    """Run blender with a hard timeout; return (ok, combined_output)."""
    blender = _find_blender()
    if not blender:
        return False, "blender binary not found on PATH or in common install locations"
    # Scrub host Python env vars: Blender's embedded interpreter breaks when
    # the parent process exports PYTHONHOME/PYTHONPATH (common inside agent
    # tool environments).
    env = {
        k: v for k, v in os.environ.items()
        if not k.upper().startswith(("PYTHONHOME", "PYTHONPATH"))
    }
    if os.name == "posix":
        env["PATH"] = "/usr/bin:/bin:" + env.get("PATH", "")
    env["PYTHONNOUSERSITE"] = "1"
    try:
        proc = subprocess.run(
            [blender] + args,
            capture_output=True,
            text=True,
            timeout=max(1, min(int(timeout_s), MAX_TIMEOUT)),
            env=env,
        )
    except subprocess.TimeoutExpired:
        return False, f"blender timed out after {timeout_s}s"
    out = (proc.stdout or "") + (proc.stderr or "")
    if len(out) > MAX_OUTPUT_CHARS:
        out = out[:MAX_OUTPUT_CHARS] + f"\n… (truncated, exit={proc.returncode})"
    ok = proc.returncode == 0
    if not ok and not out.strip():
        out = f"blender exited with code {proc.returncode} and no output"
    return ok, out


def _check():
    blender = _find_blender()
    if not blender:
        return {"available": False, "blender": None}
    try:
        proc = subprocess.run([blender, "--version"], capture_output=True, text=True, timeout=30)
        version = (proc.stdout or "").splitlines()[0].strip() if proc.stdout else "unknown"
    except Exception as e:  # binary present but unusable
        return {"available": False, "blender": blender, "error": str(e)}
    return {"available": True, "blender": blender, "version": version}


def _validate_blend_path(path):
    p = os.path.abspath(os.path.expanduser(path))
    if not p.lower().endswith(".blend"):
        raise ValueError(f"not a .blend file: {p}")
    if not os.path.isfile(p):
        raise FileNotFoundError(f"file not found: {p}")
    return p


def _validate_out_path(path):
    p = os.path.abspath(os.path.expanduser(path))
    if not p.lower().endswith(".png"):
        raise ValueError(f"out_path must end with .png: {p}")
    parent = os.path.dirname(p)
    if not os.path.isdir(parent):
        os.makedirs(parent, exist_ok=True)
    return p


def _run_script(code, timeout_s):
    if not isinstance(code, str) or not code.strip():
        raise ValueError("code must be a non-empty Python string")
    # Wrap the user code so failures are detectable: blender exits 0 even
    # when --python-expr raises, so mark the outcome explicitly.
    wrapped = (
        "import traceback\n"
        f"_expr = compile({code!r}, '<agent-script>', 'exec')\n"
        "try:\n"
        "    exec(_expr, {'__name__': '__main__'})\n"
        "    print('AGENT_SCRIPT_OK')\n"
        "except Exception:\n"
        "    traceback.print_exc()\n"
        "    print('AGENT_SCRIPT_FAILED')\n"
    )
    ok, out = _run_blender(["--background", "--factory-startup", "--python-expr", wrapped], timeout_s)
    if "AGENT_SCRIPT_FAILED" in out:
        return False, out
    return ok, out


_SCENE_SUMMARY_EXPR = (
    "import bpy\n"
    "print('BLEND_FILE', bpy.data.filepath)\n"
    "for ob in bpy.data.objects:\n"
    "    polys = len(ob.data.polygons) if ob.type == 'MESH' and ob.data else 0\n"
    "    dims = tuple(round(d, 2) for d in ob.dimensions)\n"
    "    print(f'OBJ|{ob.name}|{ob.type}|{dims}|{polys}')\n"
)


def _scene_summary(blend_path, timeout_s):
    p = _validate_blend_path(blend_path)
    code = (
        "import bpy\n"
        f"bpy.ops.wm.open_mainfile(filepath={p!r})\n"
        + _SCENE_SUMMARY_EXPR
    )
    return _run_blender(["--background", "--python-expr", code], timeout_s)


def _render_thumbnail(blend_path, out_path, resolution, timeout_s):
    p = _validate_blend_path(blend_path)
    out = _validate_out_path(out_path)
    res = max(16, min(int(resolution), 2048))
    code = (
        "import bpy\n"
        f"bpy.ops.wm.open_mainfile(filepath={p!r})\n"
        f"scene = bpy.context.scene\n"
        f"scene.render.resolution_x = {res}\n"
        f"scene.render.resolution_y = {res}\n"
        "try:\n"
        "    scene.render.engine = 'BLENDER_EEVEE'\n"
        "except Exception:\n"
        "    pass\n"
        f"scene.render.filepath = {out!r}\n"
        "bpy.ops.render.render(write_still=True)\n"
        "print('RENDER_DONE', scene.render.filepath)\n"
    )
    ok, out_text = _run_blender(["--background", "--python-expr", code], timeout_s)
    if os.path.isfile(out):
        return True, f"{out} ({os.path.getsize(out)} bytes)"
    if not ok:
        return False, out_text
    return False, f"render reported no error but no file was written to {out}"


TOOLS = [
    {
        "name": "blender_check",
        "description": "Check Blender availability: binary path and version.",
        "inputSchema": {"type": "object", "properties": {}},
    },
    {
        "name": "blender_run_script",
        "description": "Run Python code inside headless Blender (--background --python-expr).",
        "inputSchema": {
            "type": "object",
            "properties": {
                "code": {"type": "string", "description": "Python code executed with bpy available."},
                "timeout_s": {"type": "integer", "description": "Hard timeout in seconds (default 60, max 600)."},
            },
            "required": ["code"],
        },
    },
    {
        "name": "blender_scene_summary",
        "description": "Open a .blend file headlessly and list every object: name, type, dimensions, polygon count.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "blend_path": {"type": "string", "description": "Path to the .blend file."},
                "timeout_s": {"type": "integer", "description": "Hard timeout in seconds (default 60, max 600)."},
            },
            "required": ["blend_path"],
        },
    },
    {
        "name": "blender_render_thumbnail",
        "description": "Open a .blend headlessly, render a square thumbnail, and save it as PNG.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "blend_path": {"type": "string", "description": "Path to the .blend file."},
                "out_path": {"type": "string", "description": "Output .png path (created if needed)."},
                "resolution": {"type": "integer", "description": "Square resolution in px (default 512, max 2048)."},
                "timeout_s": {"type": "integer", "description": "Hard timeout in seconds (default 120, max 600)."},
            },
            "required": ["blend_path", "out_path"],
        },
    },
]


def serve_mcp():
    for raw in sys.stdin:
        line = raw.strip()
        if not line:
            continue
        try:
            msg = json.loads(line)
        except Exception:
            continue
        req_id = msg.get("id")
        method = msg.get("method", "")
        if req_id is None:
            continue
        try:
            if method == "initialize":
                result = {
                    "protocolVersion": "2024-11-05",
                    "capabilities": {"tools": {}},
                    "serverInfo": {"name": "zeroframe-blender", "version": "1.0.0"},
                }
            elif method == "ping":
                result = {}
            elif method == "tools/list":
                result = {"tools": TOOLS}
            elif method == "tools/call":
                params = msg.get("params") or {}
                name = params.get("name", "")
                args = params.get("arguments") or {}
                if name == "blender_check":
                    out = _check()
                elif name == "blender_run_script":
                    ok, text = _run_script(args.get("code", ""), args.get("timeout_s") or DEFAULT_TIMEOUT)
                    out = {"ok": ok, "output": text}
                elif name == "blender_scene_summary":
                    ok, text = _scene_summary(args["blend_path"], args.get("timeout_s") or DEFAULT_TIMEOUT)
                    out = {"ok": ok, "output": text}
                elif name == "blender_render_thumbnail":
                    ok, text = _render_thumbnail(
                        args["blend_path"],
                        args["out_path"],
                        args.get("resolution") or 512,
                        args.get("timeout_s") or 120,
                    )
                    out = {"ok": ok, "output": text}
                else:
                    raise ValueError(f"Unknown tool: {name}")
                result = {"content": [{"type": "text", "text": json.dumps(out, indent=2)}], "isError": False}
            else:
                result = {}
            resp = {"jsonrpc": "2.0", "id": req_id, "result": result}
        except Exception as e:
            resp = {
                "jsonrpc": "2.0",
                "id": req_id,
                "result": {"content": [{"type": "text", "text": f"[blender mcp error] {e}"}], "isError": True},
            }
        sys.stdout.write(json.dumps(resp) + "\n")
        sys.stdout.flush()


def main():
    if len(sys.argv) <= 1 or sys.argv[1] in ("mcp", "serve", "--mcp"):
        serve_mcp()
        return
    blender = _find_blender()
    if blender:
        os.execv(blender, [blender] + sys.argv[1:])
    sys.stderr.write("blender binary not found on PATH; run `blender mcp` for MCP stdio mode.\n")
    sys.exit(1)


if __name__ == "__main__":
    main()
