import { invokeCommand } from "./tauri";

export async function exportProjectPdf(
  projectId: string,
  destinationPath: string,
): Promise<void> {
  await invokeCommand<void>("export_project_pdf", {
    projectId,
    destinationPath,
  });
}

export async function exportChapterPdf(
  chapterId: string,
  destinationPath: string,
): Promise<void> {
  await invokeCommand<void>("export_chapter_pdf", {
    chapterId,
    destinationPath,
  });
}

export async function exportBodyPdf(
  projectId: string,
  destinationPath: string,
): Promise<void> {
  await invokeCommand<void>("export_body_pdf", {
    projectId,
    destinationPath,
  });
}

export async function exportVolumePdf(
  volumeId: string,
  destinationPath: string,
): Promise<void> {
  await invokeCommand<void>("export_volume_pdf", {
    volumeId,
    destinationPath,
  });
}
