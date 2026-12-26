import {
  AppWindow,
  FilePen,
  FileText,
  Globe,
  Info,
  KeyRound,
  LoaderCircle,
  OctagonX,
  Terminal,
  TriangleAlert,
  type LucideIcon,
} from "lucide-react";
import type { ButtonHTMLAttributes, ReactNode } from "react";
import type { ActionLevel, CapabilityKind } from "../bindings";
import { useI18n } from "../lib/i18n";
import { errorText } from "../lib/ipc";
import { SafeTextView } from "./SafeTextView";

const LEVELS: Record<ActionLevel, { icon: LucideIcon; className: string }> = {
  blocked: { icon: OctagonX, className: "border-block bg-block text-white" },
  needs_review: { icon: TriangleAlert, className: "border-amber bg-amber text-ink" },
  info: { icon: Info, className: "border-off bg-(--color-bg-surface) text-ink-soft" },
};

export function LevelBadge({ level }: { level: ActionLevel }) {
  const { t } = useI18n();
  const { icon: Icon, className } = LEVELS[level];
  return (
    <span
      className={`inline-flex shrink-0 items-center gap-1 rounded-(--radius-control) border px-1.5 py-0.5 text-(length:--font-size-caption) leading-(--line-height-caption) font-semibold whitespace-nowrap ${className}`}
    >
      <Icon size={14} aria-hidden="true" />
      {t(`action.${level}`)}
    </span>
  );
}

export const CAPABILITY_ICONS: Record<CapabilityKind, LucideIcon> = {
  file_read: FileText,
  file_write: FilePen,
  shell_exec: Terminal,
  network_access: Globe,
  secret_access: KeyRound,
  browser_control: AppWindow,
};

const BUTTONS = {
  primary: "border-ink bg-ink text-white hover:bg-(--color-brand-hover)",
  secondary: "border-(--color-border-input) bg-(--color-bg-surface) text-ink hover:border-ink hover:bg-hanji",
  danger: "border-block-deep bg-block-deep text-white hover:bg-(--color-danger-hover)",
  quiet: "border-transparent text-ink underline-offset-4 hover:underline",
};

export function Button({
  variant = "secondary",
  busy = false,
  className = "",
  children,
  disabled,
  ...rest
}: ButtonHTMLAttributes<HTMLButtonElement> & {
  variant?: keyof typeof BUTTONS;
  busy?: boolean;
}) {
  return (
    <button
      type="button"
      disabled={disabled || busy}
      className={`inline-flex min-h-(--control-height-default) items-center justify-center gap-1.5 rounded-(--radius-control) border px-3 py-1 text-(length:--font-size-body) font-semibold transition-colors disabled:cursor-not-allowed disabled:opacity-50 ${BUTTONS[variant]} ${className}`}
      {...rest}
    >
      {busy && <LoaderCircle size={16} className="animate-spin" aria-hidden="true" />}
      {children}
    </button>
  );
}

export function PageHeader({
  title,
  description,
  action,
}: {
  title: string;
  description?: string;
  action?: ReactNode;
}) {
  return (
    <header className="mb-(--section-gap) flex flex-wrap items-end justify-between gap-3">
      <div>
        <h1 className="text-(length:--font-size-h1) leading-(--line-height-h1) font-bold">{title}</h1>
        {description && <p className="mt-0.5 text-ink-soft">{description}</p>}
      </div>
      {action}
    </header>
  );
}

export function Section({
  title,
  description,
  action,
  children,
}: {
  title: string;
  description?: string;
  action?: ReactNode;
  children: ReactNode;
}) {
  return (
    <section>
      <div className="mb-3 flex flex-wrap items-end justify-between gap-2">
        <div>
          <h2 className="text-(length:--font-size-h2) leading-(--line-height-h2) font-bold">{title}</h2>
          {description && <p className="text-(length:--font-size-body-sm) text-ink-soft">{description}</p>}
        </div>
        {action}
      </div>
      {children}
    </section>
  );
}

export function Loading() {
  const { t } = useI18n();
  return (
    <p role="status" className="flex items-center gap-2 py-8 text-ink-soft">
      <LoaderCircle size={18} className="animate-spin" aria-hidden="true" />
      {t("common.loading")}
    </p>
  );
}

export function LoadError({ error, onRetry }: { error: unknown; onRetry: () => void }) {
  const { t } = useI18n();
  return (
    <div role="alert" className="rounded-(--radius-card) border border-amber bg-hanji p-4">
      <p className="flex items-center gap-2 font-semibold">
        <TriangleAlert size={18} aria-hidden="true" />
        {t("common.load_failed")}
      </p>
      <SafeTextView text={errorText(error)} className="mt-1 block font-mono text-(length:--font-size-body-sm)" />
      <Button className="mt-3" onClick={onRetry}>
        {t("common.retry")}
      </Button>
    </div>
  );
}

export function Empty({
  title,
  body,
  action,
}: {
  title: string;
  body?: string;
  action?: ReactNode;
}) {
  return (
    <div className="rounded-(--radius-card) border border-dashed border-(--color-border-default) px-(--card-padding) py-8 text-center">
      <p className="font-semibold">{title}</p>
      {body && <p className="mx-auto mt-1 max-w-prose text-ink-soft">{body}</p>}
      {action && <div className="mt-3">{action}</div>}
    </div>
  );
}

export function Segmented<T extends string>({
  label,
  value,
  options,
  onChange,
}: {
  label: string;
  value: T;
  options: ReadonlyArray<{ value: T; label: string }>;
  onChange: (value: T) => void;
}) {
  return (
    <div role="group" aria-label={label} className="flex flex-wrap gap-1">
      {options.map((option) => (
        <button
          key={option.value}
          type="button"
          aria-pressed={option.value === value}
          onClick={() => onChange(option.value)}
          className="min-h-(--control-height-default) min-w-(--control-height-default) rounded-(--radius-control) border border-line bg-(--color-bg-surface) px-3 text-(length:--font-size-body) font-medium whitespace-nowrap hover:border-ink aria-pressed:border-ink aria-pressed:bg-ink aria-pressed:text-white"
        >
          {option.label}
        </button>
      ))}
    </div>
  );
}
