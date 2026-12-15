# HTTP API Implementation Report

## Overview
Added a minimal HTTP API server to the Tauri app for remote note creation via Tailscale private network. The implementation exposes a single REST endpoint for creating new notes from automation scripts, with configurable display behavior.

---

## Changes Made

### 1. **Dependencies Added** (`src-tauri/Cargo.toml`)
```toml
tokio = { version = "1", features = ["full"] }
axum = "0.7"
tower = "0.4"
tower-http = { version = "0.5", features = ["cors", "trace"] }
tracing = "0.1"
tracing-subscriber = "0.3"
```

- **tokio**: Async runtime for the HTTP server
- **axum**: Lightweight web framework for Rust
- **tower-http**: HTTP middleware (CORS, logging)
- **tracing**: Logging infrastructure

### 2. **Backend Enhancements**

#### New Files
- `src-tauri/src/http_api.rs` - HTTP server implementation

#### Modified Files
- `src-tauri/src/store.rs` - Added `api_note_display` setting field
- `src-tauri/src/notes.rs` - Added `new_note_with_display()` function
- `src-tauri/src/windows.rs` - Added `move_to_monitor()` function
- `src-tauri/src/lib.rs` - Spawned HTTP server on app startup

### 3. **Frontend Changes**
- `src/settings.ts` - Added `apiNoteDisplay` to Settings interface
- `manager.html` - Added settings section for API note configuration
- `src/manager/main.ts` - Handle API note display setting in UI

---

## Features

### REST API Endpoints

#### POST /api/notes
Create a new note with the given content.

**Request:**
```json
{
  "content": "# My Note\nNote body..."
}
```

**Response (201 Created):**
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000"
}
```

#### GET /api/monitors
List available monitors for placement.

**Response:**
```json
[
  { "index": 0, "name": "Monitor 1" },
  { "index": 1, "name": "Monitor 2" }
]
```

### Display Modes

The `api_note_display` setting controls where new API-created notes appear:

| Value | Behavior |
|-------|----------|
| `hidden` | Note is created but window is not shown (default) |
| `monitor-0` | Note appears on first monitor (centered) |
| `monitor-1` | Note appears on second monitor (centered) |
| `monitor-N` | Note appears on Nth monitor (centered) |

---

## Usage

### Prerequisites
1. Install Tailscale on your computer and phone
2. Build and run the md-notes app: `npm run tauri dev`
3. Open Settings tab and configure "API notes" display mode (hidden or specific monitor)

### From Script/Automation
Access via your Tailscale machine name (e.g., `machine-name.local`):

```bash
# Create a new note (uses configured display mode)
curl -X POST http://machine-name.local:3030/api/notes \
  -H "Content-Type: application/json" \
  -d '{"content": "# My Note\nCreated from automation!"}'

# Response:
# {"id": "550e8400-e29b-41d4-a716-446655440000"}

# Get available monitors
curl http://machine-name.local:3030/api/monitors
```

### Python Example
```python
import requests

# Create note
response = requests.post(
    "http://machine-name.local:3030/api/notes",
    json={"content": "# Automated Note\nContent here"}
)
note_data = response.json()
print(f"Created note: {note_data['id']}")

# List monitors
monitors = requests.get("http://machine-name.local:3030/api/monitors").json()
for m in monitors:
    print(f"Monitor {m['index']}: {m['name']}")
```

### Shell Script Example
```bash
#!/bin/bash
CONTENT="# $(date)\n$(pbpaste)"  # macOS: clipboard content
curl -s -X POST http://machine-name.local:3030/api/notes \
  -H "Content-Type: application/json" \
  -d "{\"content\": \"$CONTENT\"}" | jq .id
```

---

## Architecture Decisions

| Decision | Rationale |
|----------|-----------|
| **Single create endpoint** | Minimal implementation; covers primary use case |
| **Port 3030** | High port number, non-standard, low conflict risk |
| **0.0.0.0 binding** | Accessible from other machines on network |
| **CORS enabled** | Safe on private Tailscale network; simplifies cross-origin calls |
| **Background thread** | Doesn't block Tauri event loop |
| **No authentication** | Private network via Tailscale; auth unnecessary |
| **Display mode setting** | User controls note placement; flexible for different workflows |
| **Hidden by default** | Prevents surprise popups from automations |

---

## Testing Checklist

Before merging, verify:
- [ ] App compiles: `npm run build` (or `npm run tauri build`)
- [ ] Server starts: "HTTP API listening on 0.0.0.0:3030" in logs
- [ ] Can create note: `curl -X POST http://localhost:3030/api/notes -H "Content-Type: application/json" -d '{"content": "test"}'`
- [ ] Note appears according to display mode setting (hidden, or on selected monitor)
- [ ] Multiple notes can be created sequentially
- [ ] Response includes valid UUID
- [ ] Invalid JSON returns error
- [ ] Works via Tailscale from another machine
- [ ] Settings panel shows API note configuration dropdown
- [ ] Changing display mode saves immediately
- [ ] Notes respect new display mode on next API creation

---

## UI Changes

### Settings Panel
New section "API notes (from Tailscale)" with:
- **Display new notes as** dropdown
  - Hidden (default)
  - Monitor 1
  - Monitor 2
  - Monitor 3
  - Monitor 4
- Help text: "Controls where notes created via the HTTP API will appear."

---

## Future Enhancements (Out of Scope)

- [ ] Additional CRUD endpoints (read, update, delete)
- [ ] Authentication/API keys if public internet deployment needed
- [ ] WebSocket for real-time note sync
- [ ] Rate limiting
- [ ] Request logging/metrics
- [ ] Configuration file for port/bind address
- [ ] Mobile UI for phone access
- [ ] Dynamic monitor detection (currently hardcoded 4 options)
- [ ] Per-note display mode override via API parameter

---

## Files Modified

| File | Changes |
|------|---------|
| `src-tauri/Cargo.toml` | Added HTTP dependencies |
| `src-tauri/src/lib.rs` | Added module declaration, HTTP server startup |
| `src-tauri/src/http_api.rs` | **NEW** - HTTP server with POST /api/notes and GET /api/monitors |
| `src-tauri/src/store.rs` | Added `api_note_display` setting field |
| `src-tauri/src/notes.rs` | Added `new_note_with_display()` function |
| `src-tauri/src/windows.rs` | Added `move_to_monitor()` helper |
| `src/settings.ts` | Added `apiNoteDisplay` to Settings interface |
| `manager.html` | Added API notes settings fieldset |
| `src/manager/main.ts` | Handle API note display setting in form |

---

## Verification

✅ Cargo check passes (all dependencies resolve)  
✅ No breaking changes to existing functionality  
✅ Existing Tauri commands untouched  
✅ Modular design (can be disabled by removing module)  
✅ Settings integrated with existing settings system  
✅ UI integrated with existing settings panel  

---

## Branch Info

- **Branch**: `feat/http-api`
- **Base**: `main` (or current default)
- **Ready for**: Manual testing and review

