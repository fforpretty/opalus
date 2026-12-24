export type AppPage =
  | "home"
  | "writing"
  | "knowledge"
  | "simulation"
  | "statistics"
  | "settings";

export type NavItem = {
  id: AppPage;
  label: string;
  description: string;
  /** Optional short status chip shown beside the label (e.g. Beta). */
  badge?: string;
};
