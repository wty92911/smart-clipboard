export type ContentType = "text" | "image";

export interface ClipboardItem {
  id: string;
  content_type: ContentType;
  content_text: string | null;
  content_hash: string;
  image_path: string | null;
  is_pinned: boolean;
  created_at: string;
}
