/**
 * Vendors, customers and sales orders as options of the large picker (`RichPicker`): name, code,
 * where they are and their terms, or an order's date and total. Only what the partner and order
 * services return: their balances and open-order counts are not served to this screen yet.
 */
import { Initials, type RichOption } from "@zerpto/ui";
import { useMemo } from "react";
import type { Address, Party, SalesOrder } from "../api/types";
import { useHost } from "../host";
import { formatDate } from "../lib/dates";
import { formatMoney } from "../lib/decimal";

/** The district and province, or whatever the address has of them. */
const placeOf = (address: Address | null | undefined) =>
  [address?.district ?? address?.sub_district ?? address?.village, address?.province]
    .filter(Boolean)
    .join(", ");

/** One vendor or customer as a rich option. */
export function usePartyOptions(parties: Party[] | undefined, kind: "vendor" | "customer") {
  const { t, locale } = useHost();
  return useMemo<RichOption[]>(
    () =>
      (parties ?? []).map((party) => {
        const place = placeOf(party.address);
        const contact = party.phone ?? party.email;
        const days = party.payment_terms_days;
        return {
          value: party.id,
          title: party.name,
          code: party.code,
          media: <Initials name={party.name} className="size-5 text-[10px]" />,
          details: [
            [place, contact].filter(Boolean).join(" · "),
            typeof days === "number" ? t.picker.terms(days) : "",
          ].filter(Boolean),
          stats:
            kind === "customer" && party.credit_limit
              ? [
                  {
                    label: t.picker.creditLimit,
                    value: formatMoney(party.credit_limit, "IDR", locale),
                  },
                ]
              : [],
        };
      }),
    [parties, kind, t, locale],
  );
}

/** Sales orders as rich options: number, status, dates, lines and total. */
export function useSalesOrderOptions(orders: SalesOrder[]) {
  const { t, locale } = useHost();
  return useMemo<RichOption[]>(
    () =>
      orders.map((order) => ({
        value: order.id,
        title: order.number,
        tag: { label: t.orderStatus[order.status] ?? order.status, tone: "brand" as const },
        details: [
          [
            formatDate(order.order_date, locale),
            order.delivery_date ? t.picker.expected(formatDate(order.delivery_date, locale)) : "",
            t.fields.lines(order.lines.length),
          ]
            .filter(Boolean)
            .join(" · "),
        ],
        stats: [{ label: t.picker.total, value: formatMoney(order.total, order.currency, locale) }],
      })),
    [orders, t, locale],
  );
}
