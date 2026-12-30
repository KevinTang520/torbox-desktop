import { useEffect, useRef, type ReactNode } from "react";
import { X } from "lucide-react";
export function Modal({
  title,
  close,
  children,
  wide = false,
}: {
  title: string;
  close?: () => void;
  children: ReactNode;
  wide?: boolean;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const d = ref.current!;
    d.showModal();
    return () => d.close();
  }, []);
  return (
    <dialog
      ref={ref}
      className={wide ? "wide" : ""}
      onCancel={(e) => {
        e.preventDefault();
        close?.();
      }}
    >
      <header>
        <h2>{title}</h2>
        {close && (
          <button className="icon" aria-label="Close dialog" onClick={close}>
            <X size={16} />
          </button>
        )}
      </header>
      {children}
    </dialog>
  );
}
export function bytes(n: number | null | undefined) {
  if (n == null) return "—";
  const u = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"],
    i = Math.max(
      0,
      Math.min(5, Math.floor(Math.log(Math.max(1, n)) / Math.log(1024))),
    );
  return (
    (n / 1024 ** i).toLocaleString("en-US", {
      maximumFractionDigits: i ? 1 : 0,
    }) +
    " " +
    u[i]
  );
}
export function eta(n: number | null) {
  return n == null || n < 0
    ? "—"
    : n < 60
      ? Math.ceil(n) + "s"
      : n < 3600
        ? Math.ceil(n / 60) + "m"
        : Math.floor(n / 3600) + "h " + Math.floor((n % 3600) / 60) + "m";
}
