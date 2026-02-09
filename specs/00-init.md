# Init

## 1
```markdown
# Project: "Ghost-Clip" - Production-Grade Clipboard Manager
# Context: Building a macOS/Windows clipboard tool using Tauri v2, Rust, and React.

I want to create a high-performance, native-feeling clipboard history manager.
Please spawn an **Agent Team** to execute this project.

## 🎯 Project Vision & Requirements
1.  **UX Philosophy**: "Spotlight-like". A floating, frameless window with a **native frosted glass/acrylic background**. It is toggled via a Global Shortcut (e.g., Cmd+Shift+V).
2.  **Data Policy (Retention)**: strict **3-Day Retention Policy**. Data older than 72 hours must be automatically pruned to save space.
3.  **Performance**: Must handle 10,000+ history items without UI lag. Images must be stored as **files on disk**, NOT as BLOBs in the database.
4.  **Search**: Instant "Full-Text Search" (FTS) across all text history.

---

## 👥 Agent Team Roles & Responsibilities

### 🦀 Agent A: The System Core (Rust Backend)
**Focus**: `src-tauri/` (Rust, SQL, System Hooks)
**Objectives**:
1.  **Database Design (`rusqlite`)**:
    - Enable `bundled` and `fts5` features in `Cargo.toml`.
    - Create a `clipboard` table (id, content_text, image_path, is_pinned, created_at).
    - Create an FTS5 virtual table for lightning-fast text search.
2.  **The "Janitor" (Auto-Pruning)**:
    - Implement a startup task that deletes records where `created_at < now - 3 days`.
    - **CRITICAL**: When deleting a record with an `image_path`, you MUST delete the actual file from the filesystem to prevent storage leaks.
3.  **Clipboard Listener**:
    - Use `tauri-plugin-clipboard-manager` or `arboard` to listen for changes.
    - **Security**: Ignore content that matches "password manager" patterns or has specific sensitive metadata.
    - **Deduplication**: Calculate SHA256 hash of content before inserting. Do not insert duplicates.

### 🎨 Agent B: The Visuals (Frontend)
**Focus**: `src/` (React, Tailwind CSS, Framer Motion)
**Objectives**:
1.  **Window & Vibrancy**:
    - Use `tauri-plugin-vibrancy` to achieve the "Frosted Glass" effect (NSVisualEffectMaterial on macOS, Acrylic on Windows).
    - Configure the window as `transparent: true` and `decorations: false`.
2.  **Virtual List (Performance)**:
    - Use `react-virtuoso` or `tanstack-virtual` to render the history list. This is mandatory to support 10k+ items without lag.
3.  **Search UI**:
    - A top bar input that auto-focuses on open.
    - Implement **Debouncing** (300ms) before invoking the Rust search command.
    - Highlight matching terms in the results.
4.  **Preview**:
    - If the item is an image, show a thumbnail. If text, show a truncated preview (handle whitespace correctly).

### 🏗️ Team Lead (You/User)
**Objectives**:
1.  **Configuration**: I will help define the `tauri.conf.json` permissions and capabilities.
2.  **API Contract**: I will review the `tauri::command` signatures defined in `lib.rs` to ensure Frontend/Backend compatibility.

---

## 🚀 Execution Plan (Start Here)

**Step 1: Initialization**
- Analyze the requirements.
- Initialize the Tauri v2 project structure if not present.
- Create the `Cargo.toml` with necessary dependencies: `rusqlite` (bundled, fts5), `serde`, `tauri-plugin-sql`, `tauri-plugin-global-shortcut`, `tauri-plugin-fs`, `chrono`, `sha2`, `thiserror`.

**Step 2: Database & Core**
- Agent A: Set up the SQLite connection manager and migration logic (Table creation + FTS setup).

**Step 3: UI Skeleton**
- Agent B: Set up React with Tailwind and the basic "Spotlight" layout.

**Please start by initializing the project configuration and dependencies.**
```