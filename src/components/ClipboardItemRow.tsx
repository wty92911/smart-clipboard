import { motion } from "framer-motion";
import { convertFileSrc } from "@tauri-apps/api/core";
import type { ClipboardItem } from "../types";
import { formatRelativeTime } from "../utils/time";

interface ClipboardItemRowProps {
  item: ClipboardItem;
  onPaste: (id: string) => void;
  onDelete: (id: string) => void;
  onTogglePin: (id: string) => void;
  onExpand: (item: ClipboardItem) => void;
}

export function ClipboardItemRow({
  item,
  onPaste,
  onDelete,
  onTogglePin,
  onExpand,
}: ClipboardItemRowProps) {
  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === "Enter") {
      onPaste(item.id);
    }
  };

  const isLongText =
    item.content_type === "text" &&
    item.content_text &&
    (item.content_text.length > 120 || item.content_text.split("\n").length > 2);

  const isImage = item.content_type === "image" && !!item.image_path;

  return (
    <motion.div
      initial={{ opacity: 0, y: 4 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.15 }}
      className="group flex items-start gap-3 px-4 py-2.5 cursor-pointer transition-colors"
      style={{ ["--hover-bg" as string]: undefined }}
      onClick={() => isImage ? onExpand(item) : onPaste(item.id)}
      onKeyDown={handleKeyDown}
      onMouseEnter={(e) => e.currentTarget.style.backgroundColor = "var(--hover-bg)"}
      onMouseLeave={(e) => e.currentTarget.style.backgroundColor = "transparent"}
      tabIndex={0}
      role="button"
    >
      {item.content_type === "image" && item.image_path ? (
        <img
          src={convertFileSrc(item.image_path)}
          alt="Clipboard image"
          className="w-12 h-12 rounded object-cover shrink-0"
          style={{ backgroundColor: "var(--img-bg)" }}
        />
      ) : null}

      <div className="flex-1 min-w-0">
        {item.content_type === "image" ? (
          <span className="text-sm" style={{ color: "var(--text-secondary)" }}>[Image]</span>
        ) : (
          <p
            className="text-sm whitespace-pre-wrap line-clamp-2 font-mono leading-relaxed"
            style={{ color: "var(--text-primary)" }}
          >
            {item.content_text}
          </p>
        )}
      </div>

      <div className="flex items-center gap-2 shrink-0 pt-0.5">
        {item.is_pinned && (
          <svg
            className="w-3 h-3"
            style={{ color: "var(--pin)" }}
            fill="currentColor"
            viewBox="0 0 24 24"
          >
            <path d="M16 12V4h1V2H7v2h1v8l-2 2v2h5.2v6h1.6v-6H18v-2l-2-2z" />
          </svg>
        )}
        <span
          className="text-xs whitespace-nowrap"
          style={{ color: "var(--text-muted)" }}
        >
          {formatRelativeTime(item.created_at)}
        </span>

        <div className="hidden group-hover:flex items-center gap-1">
          {(isLongText || isImage) && (
            <button
              onClick={(e) => {
                e.stopPropagation();
                onExpand(item);
              }}
              className="p-1 transition-colors"
              style={{ color: "var(--icon-muted)" }}
              onMouseEnter={(e) => e.currentTarget.style.color = "var(--icon-hover)"}
              onMouseLeave={(e) => e.currentTarget.style.color = "var(--icon-muted)"}
              title="Expand"
            >
              <svg className="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path
                  strokeLinecap="round"
                  strokeLinejoin="round"
                  strokeWidth={2}
                  d="M4 8V4m0 0h4M4 4l5 5m11-1V4m0 0h-4m4 0l-5 5M4 16v4m0 0h4m-4 0l5-5m11 5v-4m0 4h-4m4 0l-5-5"
                />
              </svg>
            </button>
          )}
          <button
            onClick={(e) => {
              e.stopPropagation();
              onTogglePin(item.id);
            }}
            className="p-1 transition-colors"
            style={{ color: "var(--icon-muted)" }}
            onMouseEnter={(e) => e.currentTarget.style.color = "var(--icon-hover)"}
            onMouseLeave={(e) => e.currentTarget.style.color = "var(--icon-muted)"}
            title={item.is_pinned ? "Unpin" : "Pin"}
          >
            <svg className="w-3.5 h-3.5" fill="currentColor" viewBox="0 0 24 24">
              <path d="M16 12V4h1V2H7v2h1v8l-2 2v2h5.2v6h1.6v-6H18v-2l-2-2z" />
            </svg>
          </button>
          <button
            onClick={(e) => {
              e.stopPropagation();
              onDelete(item.id);
            }}
            className="p-1 transition-colors hover:text-red-400/80"
            style={{ color: "var(--icon-muted)" }}
            title="Delete"
          >
            <svg className="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path
                strokeLinecap="round"
                strokeLinejoin="round"
                strokeWidth={2}
                d="M6 18L18 6M6 6l12 12"
              />
            </svg>
          </button>
        </div>
      </div>
    </motion.div>
  );
}
