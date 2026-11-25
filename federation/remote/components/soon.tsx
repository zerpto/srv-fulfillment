/**
 * How this extension shows something the design has and the API does not serve yet: visible, but
 * disabled, with a small "Soon" badge and a short title (hover text) saying what it waits for.
 * Use these and nothing else; leave a thing out when hiding it would not confuse. `todo.md` lists
 * every use and what unblocks it.
 */
import { Badge, Button, DocCard, DocFigure, TextAreaField, TextField } from "@zerpto/ui";
import { useHost } from "../host";

/** The small "Soon" pill. */
export function SoonBadge() {
  const { t } = useHost();
  return <Badge className="shrink-0">{t.soon.badge}</Badge>;
}

/**
 * A link or button that leads somewhere not available yet (another service's page, a download):
 * looks like a secondary button, cannot be used. `hint` says why, in a tooltip.
 */
export function SoonButton({
  children,
  hint,
  icon: Icon,
  variant = "secondary",
}: {
  children: React.ReactNode;
  hint: string;
  icon?: React.ComponentType<React.SVGProps<SVGSVGElement>>;
  variant?: "primary" | "secondary";
}) {
  return (
    // A disabled button shows no tooltip in some browsers: the span carries it.
    <span title={hint} className="inline-flex">
      <Button variant={variant} disabled aria-label={hint}>
        {Icon && <Icon aria-hidden="true" className="size-4" />}
        {children}
        <SoonBadge />
      </Button>
    </span>
  );
}

/** A figure of the header whose number another service has to provide. */
export function SoonFigure({ label, hint }: { label: string; hint: string }) {
  return (
    <span title={hint} className="block min-w-0 opacity-70">
      <DocFigure label={label} value="—" note={<SoonBadge />} />
    </span>
  );
}

/** A card of the page that waits for data nobody serves yet: its heading, the badge and a note. */
export function SoonCard({
  title,
  note,
  children,
}: {
  title: string;
  note: string;
  children?: React.ReactNode;
}) {
  return (
    <DocCard title={title} actions={<SoonBadge />}>
      <p className="py-1 text-sm text-zinc-500 dark:text-zinc-400">{note}</p>
      {children}
    </DocCard>
  );
}

/** A value of a fact row, a stat or a cell that nobody serves yet: a dash and the badge. */
export function SoonValue({ hint }: { hint: string }) {
  return (
    <span title={hint} className="inline-flex items-center gap-1.5 text-zinc-400">
      —<SoonBadge />
    </span>
  );
}

/** A form field the design has and the service cannot store yet: disabled, with the badge. */
export function SoonTextField({
  label,
  type,
  hint,
}: {
  label: string;
  type?: "time";
  hint: string;
}) {
  return (
    <span title={hint} className="block">
      <TextField label={label} type={type} disabled hint={<SoonBadge />} />
    </span>
  );
}

/** A text area the service cannot store yet. */
export function SoonTextArea({ label, hint }: { label: string; hint: string }) {
  return (
    <span title={hint} className="block">
      <TextAreaField label={label} rows={3} disabled hint={<SoonBadge />} />
    </span>
  );
}

/** An empty cell where the data is simply missing (a line without a price), not a missing feature. */
export function Dash() {
  const { t } = useHost();
  return (
    <span className="text-zinc-400" title={t.notAvailable}>
      —<span className="sr-only">{t.notAvailable}</span>
    </span>
  );
}
