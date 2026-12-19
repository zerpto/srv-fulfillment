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
  type SortItem,
  TextLink,
} from "@zerpto/ui";
import { useState } from "react";
import {
  rememberDeliveries,
  useDeliveryCount,
  useOrder,
  useParty,
  useWarehouses,
} from "../api/lookups";
import type { Delivery, DeliveryFilters, ListSort } from "../api/types";
import { useClient } from "../api/use-client";
import { usePagedList } from "../api/use-paged-list";
import { Notice } from "../components/notice";
import { OrderNumber } from "../components/order-number";
import { NoAccess } from "../components/page-states";
import { PostStatusBadge } from "../components/status-badges";
import { FilterBar } from "../components/filter-bar";
import { Dash } from "../components/soon";
import { useHost } from "../host";
import { formatDate } from "../lib/dates";
import { formatAmount, formatQuantity, sumQuantities } from "../lib/decimal";
import { valueOf } from "../lib/order-value";
import { sortItems, sortParam } from "../lib/sort";
import { useUrlParam } from "../lib/use-url-param";
import { access } from "../permissions";
import { paths } from "../router";

/** "To invoice" and "Invoiced" are off: no API says whether a delivery has been invoiced. */
type Filter = "all" | "draft" | "toInvoice" | "invoiced";

/** The API's sort field of each sortable column. */
const SORT_FIELDS = { number: "number", date: "delivery_date" };
const SORTS: readonly ListSort[] = ["-delivery_date", "delivery_date", "-number", "number"];

/** `/fulfillment/deliveries`: every delivery; `?order=` narrows it to one sales order. */
export function DeliveriesPage() {
  const { permissions } = useHost();
  if (!access(permissions, "sales").read) return <NoAccess />;
  return <DeliveryList />;
}

/** The customer of a delivery's sales order. */
function CustomerName({ delivery }: { delivery: Delivery }) {
  const order = useOrder("sales", delivery.sales_order_id);
  const customer = useParty("customers", order.data?.customer_id);
  if (order.isError || customer.isError) return "—";
  return <span className="block max-w-56 truncate">{customer.data?.name ?? "…"}</span>;
}

/** The delivered goods with tax, at the sales order's prices. */
function DeliveryTotal({ delivery }: { delivery: Delivery }) {
  const { locale } = useHost();
  const order = useOrder("sales", delivery.sales_order_id);
  if (order.isPending) return "…";
  const parts = delivery.lines.map((line) => ({
    orderLineId: line.so_line_id,
    quantity: line.quantity,
  }));
  const orders = order.data ? [order.data] : [];
  const subtotal = valueOf(parts, orders);
  const tax = valueOf(parts, orders, "line_tax");
  if (!subtotal || !tax) return <Dash />;
  // The column says IDR; another currency says its own.
  const currency = subtotal.currency === "IDR" ? "" : `${subtotal.currency} `;
  return (
    <span className="font-medium text-zinc-900 dark:text-white">
      {currency}
      {formatAmount(subtotal.amount + tax.amount, locale)}
    </span>
  );
}

function DeliveryList() {
  const { t, permissions, locale, search, navigate } = useHost();
  const tl = t.deliveryList;
  const { manage } = access(permissions, "sales");
  const client = useClient();
  const [filter, setFilter] = useUrlParam<Filter>("filter", "all", ["all", "draft"]);
  const [sort, setSort] = useUrlParam<ListSort>("sort", "-delivery_date", SORTS);
  const orderId = new URLSearchParams(search).get("order") ?? "";
  const [sorted, setSorted] = useState<SortItem[]>(() =>
    sortItems(sort, "-delivery_date", SORT_FIELDS),
  );
  const warehouses = useWarehouses();

  const filtersOf = (value: Filter): DeliveryFilters => ({
    status: value === "draft" ? "draft" : undefined,
    salesOrderId: orderId || undefined,
    sort,
  });
  const filters = filtersOf(filter);
  const list = usePagedList(
    (page, perPage, signal) => client.deliveries(filters, page, perPage, signal),
    JSON.stringify(filters),
    rememberDeliveries,
  );
  const all = useDeliveryCount(filtersOf("all"));
  const drafts = useDeliveryCount(filtersOf("draft"));
  const counted = (label: string, count: number | undefined) =>
    count === undefined ? label : `${label} · ${count}`;

  const units = (delivery: Delivery) =>
    formatQuantity(sumQuantities(delivery.lines.map((line) => line.quantity)), locale);

  const columns: Column<Delivery>[] = [
    {
      id: "number",
      header: tl.number,
      frozen: true,
      sortable: true,
      cell: (delivery) => (
        <>
          <TextLink href={paths.delivery(delivery.id)} className="font-mono font-medium">
            {delivery.number}
          </TextLink>
          <span className="mt-1 flex flex-col items-start gap-1 text-zinc-500 lg:hidden dark:text-zinc-400">
            <CustomerName delivery={delivery} />
            <span>{formatDate(delivery.delivery_date, locale)}</span>
            <PostStatusBadge status={delivery.status} />
          </span>
        </>
      ),
    },
    {
      id: "customer",
      header: tl.customer,
      hideBelow: "lg",
      cell: (delivery) => <CustomerName delivery={delivery} />,
    },
    {
      id: "date",
      header: tl.deliveredOn,
      hideBelow: "lg",
      sortable: true,
      cell: (delivery) => formatDate(delivery.delivery_date, locale),
    },
    {
      id: "order",
      header: tl.salesOrder,
      hideBelow: "md",
      cell: (delivery) => (
        <span className="font-mono">
          <OrderNumber kind="sales" id={delivery.sales_order_id} />
        </span>
      ),
    },
    {
      id: "warehouse",
      header: t.fields.warehouse,
      hideBelow: "lg",
      cell: (delivery) => warehouses.byId.get(delivery.warehouse_id)?.name ?? "—",
    },
    {
      id: "status",
      header: tl.status,
      hideBelow: "lg",
      cell: (delivery) => <PostStatusBadge status={delivery.status} />,
    },
    {
      id: "lines",
      header: tl.lines,
      align: "right",
      hideBelow: "xl",
      cell: (delivery) => delivery.lines.length,
    },
    { id: "units", header: tl.units, align: "right", hideBelow: "xl", cell: units },
    {
      id: "total",
      header: tl.total,
      align: "right",
      cell: (delivery) => <DeliveryTotal delivery={delivery} />,
    },
    {
      id: "menu",
      header: t.common.actions,
      srOnly: true,
      narrow: true,
      cell: (delivery) => (
        <RowMenu
          label={t.common.actions}
          items={[
            {
              label: t.common.view,
              icon: EyeIcon,
              onClick: () => navigate(paths.delivery(delivery.id)),
            },
            {
              label: t.common.edit,
              icon: PencilSquareIcon,
              onClick: () => navigate(paths.editDelivery(delivery.id)),
              hidden: !manage || delivery.status !== "draft",
            },
          ]}
        />
      ),
    },
  ];

  const createButton = manage ? (
    <TextLink href={paths.newDelivery(orderId || undefined)} variant="primary">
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
          {tl.ofOrder}: <OrderNumber kind="sales" id={orderId} />{" "}
          <TextLink href={paths.deliveries} variant="secondary">
            {tl.showAll}
          </TextLink>
        </p>
      )}
      <Section>
        <DataTable
          list={list}
          columns={columns}
          rowKey={(delivery) => delivery.id}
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
            <FilterBar<Filter>
              label={tl.filter}
              value={filter}
              onChange={setFilter}
              options={[
                { value: "all", label: counted(tl.filters.all, all) },
                { value: "draft", label: counted(tl.filters.draft, drafts) },
                {
                  value: "toInvoice",
                  label: tl.filters.toInvoice,
                  disabled: true,
                  hint: t.soon.invoiceFilter,
                },
                {
                  value: "invoiced",
                  label: tl.filters.invoiced,
                  disabled: true,
                  hint: t.soon.invoiceFilter,
                },
              ]}
            />
          }
          sort={sorted}
          onSortChange={(next) => {
            const chosen = sortParam(sorted, next, "-delivery_date", SORT_FIELDS);
            setSorted(chosen.items);
            setSort(chosen.sort as ListSort);
          }}
        />
      </Section>
    </PageContainer>
  );
}
