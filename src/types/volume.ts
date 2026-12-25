import type { VolumeMatter } from "./chapter";

export type Volume = {
  id: string;
  project_id: string;
  title: string;
  description: string;
  matter: VolumeMatter;
  sort_order: number;
  created_at: string;
  updated_at: string;
};

export type DeletePreview = {
  chapter_count: number;
  relationship_count: number;
};

export type MoveDirection = "up" | "down";

export type BookSections = {
  front_volume: Volume;
  back_volume: Volume;
  seeded_defaults: boolean;
};
