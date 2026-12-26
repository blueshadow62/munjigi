import { useMutation } from "@tanstack/react-query";
import { X } from "lucide-react";
import { useEffect, useRef, useState, type FormEvent } from "react";
import { useI18n } from "../lib/i18n";
import { features, ipc } from "../lib/ipc";
import { GITHUB_URL, LOCAL_FOLDER, unquote } from "../lib/scanInput";
import { AssetDetailView } from "./AssetDetailView";
import { Button, LoadError, Segmented } from "./ui";

type Source = "github" | "folder";

export function ScanDialog({ onClose }: { onClose: () => void }) {
  const { t } = useI18n();
  const dialog = useRef<HTMLDialogElement>(null);
  const [source, setSource] = useState<Source>(features.githubScan ? "github" : "folder");
  const [target, setTarget] = useState("");
  const [invalid, setInvalid] = useState(false);
  const scan = useMutation({
    mutationFn: (input: { source: Source; target: string }) =>
      input.source === "github" ? ipc.scanGithub(input.target) : ipc.scanLocalFolder(input.target),
  });

  useEffect(() => {
    const element = dialog.current;
    element?.showModal();
    return () => element?.close();
  }, []);

  const unsupported = source === "github" && !features.githubScan;
  const submit = (event: FormEvent) => {
    event.preventDefault();
    if (unsupported) return;
    const value = unquote(target);
    const valid = (source === "github" ? GITHUB_URL : LOCAL_FOLDER).test(value);
    setInvalid(!valid);
    if (valid) scan.mutate({ source, target: value });
  };

  return (
    <dialog
      ref={dialog}
      onCancel={(event) => {
        event.preventDefault();
        onClose();
      }}
      aria-labelledby="scan-title"
      className="m-auto max-h-[88vh] w-[calc(100vw-2*var(--space-200))] max-w-2xl overflow-auto rounded-(--radius-card) bg-paper p-6 text-ink shadow-(--shadow-md)"
    >
      <div className="mb-(--section-gap) flex items-start justify-between gap-4">
        <div>
          <h2 id="scan-title" className="text-(length:--font-size-h2) leading-(--line-height-h2) font-bold">
            {scan.data ? t("scan.result") : t("scan.title")}
          </h2>
          <p className="text-ink-soft">{t("scan.desc")}</p>
        </div>
        <button
          type="button"
          onClick={onClose}
          aria-label={t("common.close")}
          className="grid size-(--control-height-default) shrink-0 place-items-center rounded-(--radius-control) hover:bg-hanji"
        >
          <X size={20} aria-hidden="true" />
        </button>
      </div>

      {scan.data ? (
        <>
          <AssetDetailView detail={scan.data} />
          <div className="mt-(--section-gap) flex justify-end gap-2">
            <Button
              onClick={() => {
                scan.reset();
                setTarget("");
              }}
            >
              {t("scan.again")}
            </Button>
            <Button variant="primary" onClick={onClose}>
              {t("common.close")}
            </Button>
          </div>
        </>
      ) : (
        <form onSubmit={submit} className="space-y-4" noValidate>
          <Segmented
            label={t("scan.source")}
            value={source}
            onChange={(next) => {
              setSource(next);
              setInvalid(false);
              scan.reset();
            }}
            options={[
              { value: "github", label: t("scan.github") },
              { value: "folder", label: t("scan.folder") },
            ]}
          />
          {unsupported ? (
            <p className="rounded-(--radius-card) border border-amber bg-hanji px-(--card-padding) py-3">
              {t("scan.github.unsupported")}
            </p>
          ) : (
            <div>
              <label htmlFor="scan-target" className="mb-1 block font-semibold">
                {t(`scan.${source}`)}
              </label>
              <input
                id="scan-target"
                className="field py-1 font-mono"
                value={target}
                onChange={(event) => {
                  setTarget(event.target.value);
                  setInvalid(false);
                }}
                aria-invalid={invalid}
                aria-describedby="scan-hint"
                autoComplete="off"
                spellCheck={false}
                disabled={scan.isPending}
              />
              <p
                id="scan-hint"
                role={invalid ? "alert" : undefined}
                className={`mt-1 text-(length:--font-size-body-sm) ${invalid ? "font-semibold text-block-deep" : "text-ink-soft"}`}
              >
                {invalid ? t(`scan.${source}.invalid`) : t(`scan.${source}.hint`)}
              </p>
            </div>
          )}
          {scan.isError && (
            <LoadError
              error={scan.error}
              onRetry={() => scan.variables && scan.mutate(scan.variables)}
            />
          )}
          <div className="flex justify-end gap-2">
            <Button onClick={onClose}>{t("common.cancel")}</Button>
            <Button
              type="submit"
              variant="primary"
              busy={scan.isPending}
              disabled={unsupported || target.trim() === ""}
            >
              {scan.isPending ? t("scan.running") : t("scan.run")}
            </Button>
          </div>
        </form>
      )}
    </dialog>
  );
}
