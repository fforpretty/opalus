import markUrl from "../../assets/brand/opalus-mark.png";

type OpalusMarkProps = {
  className?: string;
  /** Accessible name; omit when decorative (e.g. beside visible “Virelai” text). */
  title?: string;
};

/** Product mark (legacy asset filename kept for upgrade / packaging compatibility). */
export function OpalusMark({ className, title }: OpalusMarkProps) {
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
