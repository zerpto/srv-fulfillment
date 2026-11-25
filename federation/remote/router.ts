import { BASE_ROUTE } from "./extension";

export type Route =
  | { page: "receipts" }
  | { page: "receipt-form"; id?: string }
  | { page: "receipt"; id: string }
  | { page: "deliveries" }
  | { page: "delivery-form"; id?: string }
  | { page: "delivery"; id: string }
  | { page: "not-found" };

const id = (value: string) => encodeURIComponent(value);
/** `?order=<id>` preselects an order on a list or a new document. */
const withOrder = (path: string, orderId?: string) =>
  orderId ? `${path}?${new URLSearchParams({ order: orderId })}` : path;

/** App paths of the extension's pages. Build every link with these. */
export const paths = {
  overview: BASE_ROUTE,
  receipts: `${BASE_ROUTE}/receipts`,
  receiptsOf: (orderId: string) => withOrder(`${BASE_ROUTE}/receipts`, orderId),
  newReceipt: (orderId?: string) => withOrder(`${BASE_ROUTE}/receipts/new`, orderId),
  receipt: (receiptId: string) => `${BASE_ROUTE}/receipts/${id(receiptId)}`,
  editReceipt: (receiptId: string) => `${BASE_ROUTE}/receipts/${id(receiptId)}/edit`,
  deliveries: `${BASE_ROUTE}/deliveries`,
  deliveriesOf: (orderId: string) => withOrder(`${BASE_ROUTE}/deliveries`, orderId),
  newDelivery: (orderId?: string) => withOrder(`${BASE_ROUTE}/deliveries/new`, orderId),
  delivery: (deliveryId: string) => `${BASE_ROUTE}/deliveries/${id(deliveryId)}`,
  editDelivery: (deliveryId: string) => `${BASE_ROUTE}/deliveries/${id(deliveryId)}/edit`,
};

/**
 * A customer (`ar`) or vendor (`ap`) payment's page in the payment extension (its
 * `federation/remote/router.ts`), by the id its API gives. Link it only for a user who may read the
 * payment.
 */
export const paymentPath = (kind: "ar" | "ap", paymentId: string) =>
  `/payment/${kind}/${id(paymentId)}`;

/** Which page the host's current pathname asks for. `/fulfillment` itself opens the receipts. */
export function matchRoute(path: string): Route {
  const clean = path.replace(/\/+$/, "") || "/";
  if (clean === BASE_ROUTE) return { page: "receipts" };
  if (!clean.startsWith(`${BASE_ROUTE}/`)) return { page: "not-found" };
  const [section, rawId, action, ...rest] = clean.slice(BASE_ROUTE.length + 1).split("/");
  if (rest.length > 0) return { page: "not-found" };
  const docId = rawId === undefined ? undefined : decodeURIComponent(rawId);

  if (section === "receipts") {
    if (docId === undefined) return { page: "receipts" };
    if (rawId === "new")
      return action === undefined ? { page: "receipt-form" } : { page: "not-found" };
    if (action === undefined) return { page: "receipt", id: docId };
    if (action === "edit") return { page: "receipt-form", id: docId };
    return { page: "not-found" };
  }
  if (section === "deliveries") {
    if (docId === undefined) return { page: "deliveries" };
    if (rawId === "new")
      return action === undefined ? { page: "delivery-form" } : { page: "not-found" };
    if (action === undefined) return { page: "delivery", id: docId };
    if (action === "edit") return { page: "delivery-form", id: docId };
    return { page: "not-found" };
  }
  return { page: "not-found" };
}
