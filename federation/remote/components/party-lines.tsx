/** The vendor or customer of a document on the shared party line. Read from the partner service. */
import { PartyLine } from "@zerpto/ui";
import { useOpenOrderCount } from "../api/lookups";
import type { Address, Party } from "../api/types";
import { useHost } from "../host";
import { formatMoney } from "../lib/decimal";
import { SoonValue } from "./soon";

/** The address as one line, from the street to the country. */
export function addressText(address: Address | null | undefined) {
  return [
    address?.line1,
    address?.line2,
    address?.village,
    address?.sub_district,
    address?.district,
    address?.province,
    address?.postal_code,
    address?.country,
  ]
    .filter(Boolean)
    .join(", ");
}

type Failure = { status?: number } | null;

/** While the party cannot be read, a quiet note says so and the page carries on. */
function Missing({ label, failure }: { label: string; failure: Failure }) {
  const { t } = useHost();
  return (
    <p className="text-sm text-zinc-500 dark:text-zinc-400">
      {label}: {failure ? (failure.status === 403 ? t.party.noAccess : t.party.unavailable) : "…"}
    </p>
  );
}

function useFacts(party: Party | undefined) {
  const { t } = useHost();
  const tf = t.fields;
  const address = addressText(party?.address);
  const days = party?.payment_terms_days;
  return [
    party?.tax_id ? { label: tf.taxId, value: party.tax_id, mono: true } : null,
    typeof days === "number" ? { label: tf.terms, value: tf.days(days) } : null,
    address ? { label: tf.address, value: address } : null,
  ].filter((fact) => fact !== null);
}

function Loaded({
  party,
  stats,
}: {
  party: Party;
  stats: { label: string; value: React.ReactNode }[];
}) {
  const facts = useFacts(party);
  return (
    <PartyLine
      name={party.name}
      code={party.code}
      subtitle={party.code}
      phone={party.phone ?? undefined}
      email={party.email ?? undefined}
      facts={facts}
      stats={stats}
    />
  );
}

function VendorStats({ vendor }: { vendor: Party }) {
  const { t } = useHost();
  const tf = t.fields;
  const open = useOpenOrderCount("purchasing", vendor.id);
  return (
    <Loaded
      party={vendor}
      stats={[
        { label: tf.outstanding, value: <SoonValue hint={t.soon.noFigure} /> },
        { label: tf.overdue, value: <SoonValue hint={t.soon.noFigure} /> },
        { label: tf.openOrders, value: open ?? <SoonValue hint={t.soon.noFigure} /> },
        { label: tf.lastPurchase, value: <SoonValue hint={t.soon.noFigure} /> },
      ]}
    />
  );
}

export function VendorLine({ vendor, failure }: { vendor: Party | undefined; failure: Failure }) {
  const { t } = useHost();
  return vendor ? (
    <VendorStats vendor={vendor} />
  ) : (
    <Missing label={t.party.vendor} failure={failure} />
  );
}

function CustomerStats({
  customer,
  currency,
  full,
}: {
  customer: Party;
  currency: string;
  full?: boolean;
}) {
  const { t, locale } = useHost();
  const tf = t.fields;
  const open = useOpenOrderCount("sales", customer.id);
  const limit = customer.credit_limit ? (
    formatMoney(customer.credit_limit, currency, locale)
  ) : (
    <span className="text-zinc-400">—</span>
  );
  return (
    <Loaded
      party={customer}
      stats={[
        { label: tf.outstanding, value: <SoonValue hint={t.soon.noFigure} /> },
        ...(full
          ? [
              { label: tf.overdue, value: <SoonValue hint={t.soon.noFigure} /> },
              { label: tf.openOrders, value: open ?? <SoonValue hint={t.soon.noFigure} /> },
            ]
          : []),
        { label: tf.creditLimit, value: limit },
      ]}
    />
  );
}

export function CustomerLine({
  customer,
  failure,
  currency,
  full,
}: {
  customer: Party | undefined;
  failure: Failure;
  currency: string;
  /** The view page's four figures; the form shows two. */
  full?: boolean;
}) {
  const { t } = useHost();
  return customer ? (
    <CustomerStats customer={customer} currency={currency} full={full} />
  ) : (
    <Missing label={t.party.customer} failure={failure} />
  );
}
