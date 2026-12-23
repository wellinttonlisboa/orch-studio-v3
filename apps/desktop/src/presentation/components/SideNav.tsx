import { Link } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { useUiStore } from "@/stores/uiStore";

const links = [
  { to: "/", key: "nav.home" as const },
  { to: "/agents", key: "nav.agents" as const },
  { to: "/projects", key: "nav.projects" as const },
  { to: "/board", key: "nav.board" as const },
  { to: "/git", key: "nav.git" as const },
  { to: "/terminal", key: "nav.terminal" as const },
];

export function SideNav({ collapsed }: { collapsed: boolean }) {
  const { t } = useTranslation();
  const setNavCollapsed = useUiStore((s) => s.setNavCollapsed);

  return (
    <nav
      className={`flex shrink-0 flex-col border-r border-[var(--color-border-subtle)] bg-[var(--color-surface-2)] transition-[width] duration-200 motion-reduce:transition-none ${
        collapsed ? "w-14" : "w-52"
      }`}
      aria-label={t("app.title")}
    >
      <div className="flex flex-1 flex-col gap-1 p-2">
        {links.map((item) => (
          <Link
            key={item.to}
            to={item.to}
            className="rounded-md px-3 py-2 text-sm text-[var(--color-text-secondary)] hover:bg-[var(--color-surface-3)] hover:text-[var(--color-text-primary)] [&.active]:bg-[var(--color-accent-muted)] [&.active]:text-[var(--color-text-primary)]"
            activeProps={{ className: "active" }}
          >
            {collapsed ? item.key.split(".")[1].slice(0, 1).toUpperCase() : t(item.key)}
          </Link>
        ))}
      </div>
      <button
        type="button"
        className="m-2 rounded border border-[var(--color-border-subtle)] px-2 py-1 text-xs text-[var(--color-text-secondary)] hover:bg-[var(--color-surface-3)]"
        onClick={() => setNavCollapsed(!collapsed)}
        aria-expanded={!collapsed}
      >
        {collapsed ? t("shell.nav.expand") : t("shell.nav.collapse")}
      </button>
    </nav>
  );
}
