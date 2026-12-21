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
};
