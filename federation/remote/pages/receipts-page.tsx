import { EyeIcon, PencilSquareIcon, PlusIcon } from "@heroicons/react/20/solid";
import { TruckIcon } from "@heroicons/react/24/outline";
import {
  type Column,
  DataTable,
  EmptyState,
  PageContainer,
  PageHeader,
  RowMenu,
  Section,
  SegmentedControl,
  type SortItem,
  TextLink,
} from "@zerpto/ui";
import { useState } from "react";
import { usePartyNames, usePurchaseOrders, useReceiptCount, useWarehouses } from "../api/lookups";
import type { GoodsReceipt, ListSort, ReceiptFilters } from "../api/types";
import { useClient } from "../api/use-client";
import { usePagedList } from "../api/use-paged-list";
import { Notice } from "../components/notice";
import { OrderNumber, OrderNumbers } from "../components/order-number";
import { NoAccess } from "../components/page-states";
import { BillingBadge, PostStatusBadge } from "../components/status-badges";
import { Dash } from "../components/soon";
import { useHost } from "../host";
import { formatDate } from "../lib/dates";
import { formatAmount, formatQuantity, sumQuantities } from "../lib/decimal";
import { valueOf } from "../lib/order-value";
import { sortItems, sortParam } from "../lib/sort";
import { useUrlParam } from "../lib/use-url-param";
import { access } from "../permissions";
import { paths } from "../router";

const FILTERS = ["all", "draft", "toBill", "billed"] as const;
type Filter = (typeof FILTERS)[number];

const BY_FILTER: Record<Filter, Pick<ReceiptFilters, "status" | "billingStatus">> = {
  all: {},
  draft: { status: "draft" },
  toBill: { status: "posted", billingStatus: "unbilled" },
  billed: { billingStatus: "billed" },
};

/** The API's sort field of each sortable column. */
const SORT_FIELDS = { number: "number", date: "received_date" };
const SORTS: readonly ListSort[] = ["-received_date", "received_date", "-number", "number"];

/** `/fulfillment/receipts`: every goods receipt; `?order=` narrows it to one purchase order. */
export function ReceiptsPage() {
  const { permissions } = useHost();
  if (!access(permissions, "purchasing").read) return <NoAccess />;
  return <ReceiptList />;
}

/** The receipt's value at its orders' prices. */
function ReceiptValue({ receipt }: { receipt: GoodsReceipt }) {
  const { locale } = useHost();
  const orders = usePurchaseOrders(receipt.purchase_order_ids);
  if (orders.isPending) return "…";
  const value = valueOf(
    receipt.lines.map((line) => ({ orderLineId: line.po_line_id, quantity: line.quantity })),
    orders.data ?? [],
  );
  if (!value) return <Dash />;
  // The column says IDR; another currency says its own.
  const currency = value.currency === "IDR" ? "" : `${value.currency} `;
  return (
    <span className="font-medium text-zinc-900 dark:text-white">
      {currency}
      {formatAmount(value.amount, locale)}
    </span>
  );
}

function ReceiptList() {
  const { t, permissions, locale, search, navigate } = useHost();
  const tl = t.receiptList;
  const { manage } = access(permissions, "purchasing");
  const client = useClient();
  const [filter, setFilter] = useUrlParam<Filter>("filter", "all", FILTERS);
  const [sort, setSort] = useUrlParam<ListSort>("sort", "-received_date", SORTS);
  const orderId = new URLSearchParams(search).get("order") ?? "";
  const [sorted, setSorted] = useState<SortItem[]>(() =>
    sortItems(sort, "-received_date", SORT_FIELDS),
  );
  const warehouses = useWarehouses();

  const filtersOf = (value: Filter): ReceiptFilters => ({
    ...BY_FILTER[value],
    purchaseOrderId: orderId || undefined,
    sort,
  });
  const filters = filtersOf(filter);
  const list = usePagedList(
    (page, perPage, signal) => client.receipts(filters, page, perPage, signal),
    JSON.stringify(filters),
  );
  const counts: Record<Filter, number | undefined> = {
    all: useReceiptCount(filtersOf("all")),
    draft: useReceiptCount(filtersOf("draft")),
    toBill: useReceiptCount(filtersOf("toBill")),
    billed: useReceiptCount(filtersOf("billed")),
  };
  const vendors = usePartyNames(
    "vendors",
    list.rows.map((receipt) => receipt.vendor_id),
  );

  const vendorName = (receipt: GoodsReceipt) => vendors.get(receipt.vendor_id) ?? "—";
  const quantity = (receipt: GoodsReceipt) =>
    formatQuantity(sumQuantities(receipt.lines.map((line) => line.quantity)), locale);
  const billing = (receipt: GoodsReceipt) =>
    receipt.status === "posted" ? <BillingBadge status={receipt.billing_status} /> : "—";

  const columns: Column<GoodsReceipt>[] = [
    {
      id: "number",
      header: tl.number,
      frozen: true,
      sortable: true,
      cell: (receipt) => (
        <>
          <TextLink href={paths.receipt(receipt.id)} className="font-mono font-medium">
            {receipt.number}
          </TextLink>
          <span className="mt-1 flex flex-col items-start gap-1 text-zinc-500 lg:hidden dark:text-zinc-400">
            <span>{vendorName(receipt)}</span>
            <span>{formatDate(receipt.received_date, locale)}</span>
            <PostStatusBadge status={receipt.status} />
          </span>
        </>
      ),
    },
    {
      id: "date",
      header: tl.receivedOn,
      hideBelow: "lg",
      sortable: true,
      cell: (receipt) => formatDate(receipt.received_date, locale),
    },
    {
      id: "vendor",
      header: tl.vendor,
      hideBelow: "lg",
      cell: (receipt) => <span className="block max-w-56 truncate">{vendorName(receipt)}</span>,
    },
    {
      id: "orders",
      header: tl.orders,
      hideBelow: "lg",
      cell: (receipt) => (
        <span className="font-mono">
          <OrderNumbers kind="purchasing" ids={receipt.purchase_order_ids} />
        </span>
      ),
    },
    {
      id: "warehouse",
      header: t.fields.warehouse,
      hideBelow: "xl",
      cell: (receipt) => warehouses.byId.get(receipt.warehouse_id)?.name ?? "—",
    },
    {
      id: "quantity",
      header: tl.quantity,
      align: "right",
      hideBelow: "md",
      cell: quantity,
    },
    {
      id: "value",
      header: tl.value,
      align: "right",
      cell: (receipt) => <ReceiptValue receipt={receipt} />,
    },
    { id: "billing", header: tl.billing, hideBelow: "md", cell: billing },
    {
      id: "status",
      header: tl.status,
      hideBelow: "lg",
      cell: (receipt) => <PostStatusBadge status={receipt.status} />,
    },
    {
      id: "menu",
      header: t.common.actions,
      srOnly: true,
      narrow: true,
      cell: (receipt) => (
        <RowMenu
          label={t.common.actions}
          items={[
            {
              label: t.common.view,
              icon: EyeIcon,
              onClick: () => navigate(paths.receipt(receipt.id)),
            },
            {
              label: t.common.edit,
              icon: PencilSquareIcon,
              onClick: () => navigate(paths.editReceipt(receipt.id)),
              hidden: !manage || receipt.status !== "draft",
            },
          ]}
        />
      ),
    },
  ];

  const createButton = manage ? (
    <TextLink href={paths.newReceipt(orderId || undefined)} variant="primary">
      <PlusIcon aria-hidden="true" className="size-4" />
      {tl.create}
    </TextLink>
  ) : undefined;

  return (
    <PageContainer>
      <PageHeader icon={TruckIcon} title={tl.title} actions={createButton} />
      <Notice />
      {orderId && (
        <p className="mb-3 text-sm text-zinc-600 dark:text-zinc-300">
          {tl.ofOrder}: <OrderNumber kind="purchasing" id={orderId} />{" "}
          <TextLink href={paths.receipts} variant="secondary">
            {tl.showAll}
          </TextLink>
        </p>
      )}
      <Section>
        <DataTable
          list={list}
          columns={columns}
          rowKey={(receipt) => receipt.id}
          empty={
            <EmptyState
              icon={TruckIcon}
              title={tl.empty}
              description={tl.emptyBody}
              action={createButton}
            />
          }
          filtered={filter !== "all" || orderId !== ""}
          isSearchable
          searchDisabled
          searchPlaceholder={tl.search}
          searchLabel={`${tl.search} (${t.soon.badge}: ${t.soon.search})`}
          filters={
            <SegmentedControl
              label={tl.filter}
              size="sm"
              value={filter}
              onChange={setFilter}
              options={FILTERS.map((value) => ({
                value,
                label:
                  counts[value] === undefined
                    ? tl.filters[value]
                    : `${tl.filters[value]} · ${counts[value]}`,
              }))}
            />
          }
          sort={sorted}
          onSortChange={(next) => {
            const chosen = sortParam(sorted, next, "-received_date", SORT_FIELDS);
            setSorted(chosen.items);
            setSort(chosen.sort as ListSort);
          }}
        />
      </Section>
    </PageContainer>
  );
}
