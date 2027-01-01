import { invokeCommand } from "./tauri";

export type ExportFormat = "pdf" | "docx";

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

export async function exportProjectDocx(
  projectId: string,
  destinationPath: string,
): Promise<void> {
  await invokeCommand<void>("export_project_docx", {
    projectId,
    destinationPath,
  });
}

export async function exportChapterDocx(
  chapterId: string,
  destinationPath: string,
): Promise<void> {
  await invokeCommand<void>("export_chapter_docx", {
    chapterId,
    destinationPath,
  });
}

export async function exportBodyDocx(
  projectId: string,
  destinationPath: string,
): Promise<void> {
  await invokeCommand<void>("export_body_docx", {
    projectId,
    destinationPath,
  });
}

export async function exportVolumeDocx(
  volumeId: string,
  destinationPath: string,
): Promise<void> {
  await invokeCommand<void>("export_volume_docx", {
    volumeId,
    destinationPath,
  });
}
