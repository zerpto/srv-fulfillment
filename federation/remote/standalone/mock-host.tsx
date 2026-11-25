import { ExtensionScope, SegmentedControl, SwitchField, UiProvider } from "@zerpto/ui";
import type { ExtensionLocale } from "@zerpto/ui/extension";
import { useEffect, useState } from "react";
import { BASE_ROUTE, EXTENSION_KEY } from "../extension";
import Routes from "../Routes";
import { permissionKeys } from "../permissions";
import { mockApiFetch } from "./mock-api";
import { MockLink, navigate, useLocation } from "./mock-router";

/** Stands in for the web app: the provider, the extension scope and the props of `./Routes`. */
export function MockHost() {
  const { path, search } = useLocation();
  const [locale, setLocale] = useState<ExtensionLocale>("en");
  const [dark, setDark] = useState(false);

  useEffect(() => {
    if (path === "/") navigate(BASE_ROUTE, { replace: true });
  }, [path]);
  useEffect(() => {
    document.documentElement.classList.toggle("dark", dark);
    document.documentElement.lang = locale;
  }, [dark, locale]);

  return (
    <UiProvider locale={locale} Link={MockLink}>
      <header className="flex flex-wrap items-center gap-4 border-b border-zinc-200 px-(--gutter) py-2 dark:border-white/10">
        <SegmentedControl
          size="sm"
          label="Language"
          value={locale}
          onChange={setLocale}
          options={[
            { value: "en", label: "EN" },
            { value: "id", label: "ID" },
          ]}
        />
        <SwitchField label="Dark" checked={dark} onChange={setDark} />
        {/* The web app's menu. */}
        <nav className="flex gap-3 text-sm">
          <MockLink href={`${BASE_ROUTE}/receipts`}>Goods receipts</MockLink>
          <MockLink href={`${BASE_ROUTE}/deliveries`}>Deliveries</MockLink>
        </nav>
      </header>
      <main className="px-(--gutter) pb-6">
        <ExtensionScope name={EXTENSION_KEY}>
          <Routes
            path={path}
            search={search}
            locale={locale}
            // Everything the manifest declares, so every screen can be tried, and the keys of
            // invoicing and payment for their steps and buttons (their pages are not part of
            // this mock).
            permissions={[
              ...permissionKeys,
              "zerpto.invoicing.ar.manage",
              "zerpto.invoicing.ap.manage",
              "zerpto.payment.ar.read",
              "zerpto.payment.ap.read",
            ]}
            navigate={navigate}
            Link={MockLink}
            apiFetch={mockApiFetch}
          />
        </ExtensionScope>
      </main>
    </UiProvider>
  );
}
