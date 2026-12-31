import markUrl from "../../assets/brand/virelai-mark.png";

type VirelaiMarkProps = {
  className?: string;
  /** Accessible name; omit when decorative (e.g. beside visible “Virelai” text). */
  title?: string;
};

/** Product mark. */
export function VirelaiMark({ className, title }: VirelaiMarkProps) {
  const decorative = title == null || title === "";
  return (
    <img
      className={className}
      src={markUrl}
      alt={decorative ? "" : title}
      aria-hidden={decorative ? true : undefined}
      draggable={false}
    />
  );
}
