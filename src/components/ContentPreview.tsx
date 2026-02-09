import { motion } from "framer-motion";
import { convertFileSrc } from "@tauri-apps/api/core";
import type { ClipboardItem } from "../types";
import { formatRelativeTime } from "../utils/time";

interface ContentPreviewProps {
  item: ClipboardItem;
  onClose: () => void;
  onPaste: (id: string) => void;
}

export function ContentPreview({ item, onClose, onPaste }: ContentPreviewProps) {
  return (
    <motion.div
      initial={{ opacity: 0 }}
      animate={{ opacity: 1 }}
      transition={{ duration: 0.12 }}
      className="flex flex-col h-full"
    >
      {/* Header */}
      <div
        className="flex items-center justify-between px-4 py-3 border-b"
        style={{ borderColor: "var(--border)" }}
      >
        <div className="flex items-center gap-2">
          <button
            onClick={onClose}
            className="p-1 transition-colors"
            style={{ color: "var(--icon)" }}
            onMouseEnter={(e) => e.currentTarget.style.color = "var(--icon-strong-hover)"}
            onMouseLeave={(e) => e.currentTarget.style.color = "var(--icon)"}
            title="Back"
          >
            <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path
                strokeLinecap="round"
                strokeLinejoin="round"
                strokeWidth={2}
                d="M15 19l-7-7 7-7"
              />
            </svg>
          </button>
          <span className="text-xs" style={{ color: "var(--text-muted)" }}>
            {formatRelativeTime(item.created_at)}
          </span>
          {item.is_pinned && (
            <svg className="w-3 h-3" style={{ color: "var(--icon)" }} fill="currentColor" viewBox="0 0 24 24">
              <path d="M16 12V4h1V2H7v2h1v8l-2 2v2h5.2v6h1.6v-6H18v-2l-2-2z" />
            </svg>
          )}
        </div>
        <button
          onClick={() => onPaste(item.id)}
          className="px-3 py-1 text-xs rounded transition-colors"
          style={{
            backgroundColor: "var(--btn-bg)",
            color: "var(--btn-text)",
          }}
          onMouseEnter={(e) => e.currentTarget.style.backgroundColor = "var(--btn-bg-hover)"}
          onMouseLeave={(e) => e.currentTarget.style.backgroundColor = "var(--btn-bg)"}
        >
          Paste
        </button>
      </div>

      {/* Content */}
      <div className="flex-1 overflow-auto p-4">
        {item.content_type === "image" && item.image_path ? (
          <img
            src={convertFileSrc(item.image_path)}
            alt="Clipboard image"
            className="max-w-full rounded"
            style={{ backgroundColor: "var(--img-bg)" }}
          />
        ) : (
          <pre
            className="text-sm whitespace-pre-wrap break-words font-mono leading-relaxed"
            style={{ color: "var(--text-primary)" }}
          >
            {item.content_text}
          </pre>
        )}
      </div>

      {/* Footer - character count */}
      {item.content_type === "text" && item.content_text && (
        <div className="px-4 py-2 border-t" style={{ borderColor: "var(--border)" }}>
          <span className="text-xs" style={{ color: "var(--text-subtle)" }}>
            {item.content_text.length} chars / {item.content_text.split("\n").length} lines
          </span>
        </div>
      )}
    </motion.div>
  );
}
