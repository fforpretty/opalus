import { invokeCommand } from "./tauri";

export type CustomEditorFontMeta = {
  display_name: string;
  file_name: string;
  format: string;
};

export type CustomEditorFontPayload = {
  display_name: string;
  format: string;
  data_base64: string;
};

export function importEditorFont(path: string): Promise<CustomEditorFontMeta> {
  return invokeCommand<CustomEditorFontMeta>("import_editor_font", { path });
}

export function getEditorCustomFontMeta(): Promise<CustomEditorFontMeta | null> {
  return invokeCommand<CustomEditorFontMeta | null>(
    "get_editor_custom_font_meta",
  );
}

export function loadEditorCustomFont(): Promise<CustomEditorFontPayload | null> {
  return invokeCommand<CustomEditorFontPayload | null>(
    "load_editor_custom_font",
  );
}

export function clearEditorCustomFont(): Promise<void> {
  return invokeCommand<void>("clear_editor_custom_font");
}
