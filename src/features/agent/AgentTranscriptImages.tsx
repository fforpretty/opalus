import {
  useCallback,
  useState,
  type MouseEvent as ReactMouseEvent,
} from "react";
import { save } from "@tauri-apps/plugin-dialog";
import {
  ContextMenu,
  type ContextMenuItem,
} from "../../components/ContextMenu";
import { useContextMenu } from "../../components/useContextMenu";
import { useT } from "../../i18n";
import {
  exportBase64ImageToPath,
  journalImageDataUrl,
} from "../../services/agentImages";
import { mimeToImageExtension } from "../../services/mediaAssets";
import type { AgentJournalImage } from "../../types/agent";

type AgentTranscriptImagesProps = {
  images: AgentJournalImage[];
};

export function AgentTranscriptImages({ images }: AgentTranscriptImagesProps) {
  const t = useT();
  const { open, x, y, openAt, close } = useContextMenu();
  const [items, setItems] = useState<ContextMenuItem[]>([]);
  const [exportError, setExportError] = useState<string | null>(null);

  const onImageContextMenu = useCallback(
    (event: ReactMouseEvent, image: AgentJournalImage) => {
      event.preventDefault();
      event.stopPropagation();
      setExportError(null);
      setItems([
        {
          id: "exportImage",
          label: t("agent.image.export"),
          onSelect: () => {
            void (async () => {
              try {
                const ext = mimeToImageExtension(image.mime);
                const base =
                  image.label
                    .trim()
                    .replace(/[<>:"/\\|?*]+/g, "_")
                    .replace(/[\x00-\x1f]/g, "_")
                    .replace(/\.[^.]+$/, "") ||
                  t("agent.image.exportDefaultName");
                const path = await save({
                  title: t("agent.image.exportDialogTitle"),
                  filters: [
                    {
                      name: t("agent.image.exportFilter"),
                      extensions: [ext],
                    },
                  ],
                  defaultPath: `${base}.${ext}`,
                });
                if (path === null) {
                  return;
                }
                await exportBase64ImageToPath({
                  destinationPath: path,
                  dataBase64: image.data_base64,
                });
              } catch {
                setExportError(t("agent.image.exportFailed"));
              }
            })();
          },
        },
      ]);
      openAt(event);
    },
    [openAt, t],
  );

  if (images.length === 0) {
    return null;
  }

  return (
    <div className="agent-transcript__images">
      <ul className="agent-transcript__image-list">
        {images.map((image) => (
          <li key={image.id} className="agent-transcript__image-item">
            <img
              className="agent-transcript__image"
              src={journalImageDataUrl(image)}
              alt=""
              onContextMenu={(event) => onImageContextMenu(event, image)}
            />
          </li>
        ))}
      </ul>
      {exportError ? (
        <p className="status status--error">{exportError}</p>
      ) : null}
      <ContextMenu
        open={open}
        x={x}
        y={y}
        items={items}
        onClose={close}
        ariaLabel={t("agent.image.exportMenu")}
      />
    </div>
  );
}
