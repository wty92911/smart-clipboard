import { Virtuoso } from "react-virtuoso";
import { ClipboardItemRow } from "./ClipboardItemRow";
import type { ClipboardItem } from "../types";

interface ClipboardListProps {
  items: ClipboardItem[];
  isSearching: boolean;
  onPaste: (id: string) => void;
  onDelete: (id: string) => void;
  onTogglePin: (id: string) => void;
  onExpand: (item: ClipboardItem) => void;
}

export function ClipboardList({
  items,
  isSearching,
  onPaste,
  onDelete,
  onTogglePin,
  onExpand,
}: ClipboardListProps) {
  if (items.length === 0) {
    return (
      <div className="flex-1 flex items-center justify-center">
        <p className="text-sm" style={{ color: "var(--text-muted)" }}>
          {isSearching ? "No results found" : "No clipboard history yet"}
        </p>
      </div>
    );
  }

  return (
    <div className="flex-1 overflow-hidden">
      <Virtuoso
        data={items}
        itemContent={(_index, item) => (
          <ClipboardItemRow
            item={item}
            onPaste={onPaste}
            onDelete={onDelete}
            onTogglePin={onTogglePin}
            onExpand={onExpand}
          />
        )}
        style={{ height: "100%" }}
      />
    </div>
  );
}
