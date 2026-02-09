import { useState, useEffect, useCallback } from "react";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { SearchBar } from "./components/SearchBar";
import { ClipboardList } from "./components/ClipboardList";
import { ContentPreview } from "./components/ContentPreview";
import { useClipboardHistory } from "./hooks/useClipboardHistory";
import { useDebounce } from "./hooks/useDebounce";
import { useTheme } from "./hooks/useTheme";
import type { ClipboardItem } from "./types";

function App() {
  const {
    items,
    loading,
    query,
    setQuery,
    fetchHistory,
    searchItems,
    pasteItem,
    deleteItem,
    togglePin,
  } = useClipboardHistory();

  const { toggleTheme } = useTheme();
  const [expandedItem, setExpandedItem] = useState<ClipboardItem | null>(null);
  const debouncedQuery = useDebounce(query, 300);

  // Fetch or search based on debounced query
  useEffect(() => {
    if (debouncedQuery.trim()) {
      searchItems(debouncedQuery);
    } else {
      fetchHistory();
    }
  }, [debouncedQuery, fetchHistory, searchItems]);

  // Listen for clipboard changes from backend
  useEffect(() => {
    const unlisten = listen("clipboard-changed", () => {
      if (!query.trim()) {
        fetchHistory();
      }
    });
    return () => {
      unlisten.then((fn) => fn());
    };
  }, [fetchHistory, query]);

  // Auto-focus search on window focus, auto-hide on blur
  useEffect(() => {
    const unlisten = getCurrentWindow().onFocusChanged(({ payload: focused }) => {
      if (focused) {
        const input = document.querySelector<HTMLInputElement>(
          'input[type="text"]'
        );
        input?.focus();
      } else {
        // Auto-hide when clicking outside the window
        getCurrentWindow().hide();
      }
    });
    return () => {
      unlisten.then((fn) => fn());
    };
  }, []);

  // Escape to hide window or close expanded preview
  const handleKeyDown = useCallback(
    (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        if (expandedItem) {
          setExpandedItem(null);
        } else {
          getCurrentWindow().hide();
        }
      }
    },
    [expandedItem]
  );

  useEffect(() => {
    document.addEventListener("keydown", handleKeyDown);
    return () => document.removeEventListener("keydown", handleKeyDown);
  }, [handleKeyDown]);

  const handleSearch = useCallback(
    (value: string) => {
      setQuery(value);
    },
    [setQuery]
  );

  return (
    <div className="flex flex-col h-screen w-screen overflow-hidden">
      {expandedItem ? (
        <ContentPreview
          item={expandedItem}
          onClose={() => setExpandedItem(null)}
          onPaste={(id) => {
            setExpandedItem(null);
            pasteItem(id);
          }}
        />
      ) : (
        <>
          <SearchBar
            query={query}
            setQuery={handleSearch}
            onSearch={handleSearch}
            onToggleTheme={toggleTheme}
          />
          {loading && items.length === 0 ? (
            <div className="flex-1 flex items-center justify-center">
              <p className="text-sm" style={{ color: "var(--text-muted)" }}>
                Loading...
              </p>
            </div>
          ) : (
            <ClipboardList
              items={items}
              isSearching={!!query.trim()}
              onPaste={pasteItem}
              onDelete={deleteItem}
              onTogglePin={togglePin}
              onExpand={setExpandedItem}
            />
          )}
        </>
      )}
    </div>
  );
}

export default App;
