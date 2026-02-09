import { useState, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { ClipboardItem } from "../types";

export function useClipboardHistory() {
  const [items, setItems] = useState<ClipboardItem[]>([]);
  const [loading, setLoading] = useState(false);
  const [query, setQuery] = useState("");

  const fetchHistory = useCallback(async (limit = 100, offset = 0) => {
    setLoading(true);
    try {
      const result = await invoke<ClipboardItem[]>("get_history", {
        limit,
        offset,
      });
      setItems(result);
    } catch (err) {
      console.error("Failed to fetch history:", err);
    } finally {
      setLoading(false);
    }
  }, []);

  const searchItems = useCallback(async (searchQuery: string) => {
    setLoading(true);
    try {
      const result = await invoke<ClipboardItem[]>("search_items", {
        query: searchQuery,
      });
      setItems(result);
    } catch (err) {
      console.error("Failed to search items:", err);
    } finally {
      setLoading(false);
    }
  }, []);

  const pasteItem = useCallback(async (id: string) => {
    try {
      await invoke("paste_item", { id });
      await getCurrentWindow().hide();
    } catch (err) {
      console.error("Failed to paste item:", err);
    }
  }, []);

  const deleteItem = useCallback(
    async (id: string) => {
      try {
        await invoke("delete_item", { id });
        setItems((prev) => prev.filter((item) => item.id !== id));
      } catch (err) {
        console.error("Failed to delete item:", err);
      }
    },
    []
  );

  const togglePin = useCallback(
    async (id: string) => {
      try {
        await invoke("toggle_pin", { id });
        setItems((prev) =>
          prev.map((item) =>
            item.id === id ? { ...item, is_pinned: !item.is_pinned } : item
          )
        );
      } catch (err) {
        console.error("Failed to toggle pin:", err);
      }
    },
    []
  );

  const clearHistory = useCallback(async () => {
    try {
      await invoke("clear_history");
      setItems([]);
    } catch (err) {
      console.error("Failed to clear history:", err);
    }
  }, []);

  return {
    items,
    loading,
    query,
    setQuery,
    fetchHistory,
    searchItems,
    pasteItem,
    deleteItem,
    togglePin,
    clearHistory,
  };
}
