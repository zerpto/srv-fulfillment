import { EXTENSION_KEY } from "./extension";

/** `purchasing` covers goods receipts, `sales` covers deliveries (see `manifest.yaml`). */
export type Area = "purchasing" | "sales";

/** The permissions `manifest.yaml` declares, as the host passes them. */
export const permissionKeys = [
  "purchasing.read",
  "purchasing.manage",
  "sales.read",
  "sales.manage",
].map((permission) => `zerpto.${EXTENSION_KEY}.${permission}`);

/**
 * What the user may do with goods receipts (`purchasing`) or deliveries (`sales`), from the
 * `permissions` the host passes. For showing and hiding controls only; the API enforces access.
 * `.manage` also reads.
 */
export function access(permissions: readonly string[], area: Area) {
  const manage = permissions.includes(`zerpto.${EXTENSION_KEY}.${area}.manage`);
  return {
    manage,
    read: manage || permissions.includes(`zerpto.${EXTENSION_KEY}.${area}.read`),
  };
}

/**
 * What the user may do with customer invoices (`ar`) or vendor bills (`ap`), which are the
 * invoicing extension's (see `srv.invoicing/manifest.yaml`). `.manage` also reads.
 */
export function billingAccess(permissions: readonly string[], kind: "ar" | "ap") {
  const manage = permissions.includes(`zerpto.invoicing.${kind}.manage`);
  return { manage, read: manage || permissions.includes(`zerpto.invoicing.${kind}.read`) };
}

/**
 * Whether the user may read customer (`ar`) or vendor (`ap`) payments, which are the payment
 * extension's (see `srv.payment/manifest.yaml`). `.manage` also reads.
 */
export function readsPayments(permissions: readonly string[], kind: "ar" | "ap") {
  return ["read", "manage"].some((level) =>
    permissions.includes(`zerpto.payment.${kind}.${level}`),
  );
}
