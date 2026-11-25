import { TruckIcon } from "@heroicons/react/24/outline";
import { EmptyState, PageContainer } from "@zerpto/ui";
import { useState } from "react";
import { useDelivery } from "../api/lookups";
import { DeliveryView } from "../components/delivery-view";
import { NoAccess, PageError, PageSkeleton } from "../components/page-states";
import { useHost } from "../host";
import { access } from "../permissions";
import { paths } from "../router";

/**
 * `/fulfillment/deliveries/{id}`: one delivery as a document page. The API has no
 * `GET /v1/sales/deliveries/{id}`, so the delivery comes from the list (usually already loaded by
 * the list page), see `useDelivery`.
 */
export function DeliveryDetailPage({ id }: { id: string }) {
  const { permissions } = useHost();
  if (!access(permissions, "sales").read) return <NoAccess />;
  return <DeliveryLoader id={id} />;
}

/** The delivery was looked for in the list and is not there. */
export function DeliveryNotFound() {
  const { t, Link } = useHost();
  return (
    <PageContainer>
      <EmptyState
        icon={TruckIcon}
        title={t.notFoundTitle}
        description={t.delivery.notFound}
        action={
          <Link href={paths.deliveries} className="text-sm font-medium underline">
            {t.common.back}
          </Link>
        }
      />
    </PageContainer>
  );
}

function DeliveryLoader({ id }: { id: string }) {
  const query = useDelivery(id);
  const [notice, setNotice] = useState<string | null>(null);
  if (query.isPending) return <PageSkeleton />;
  if (query.error?.status === 404) return <DeliveryNotFound />;
  if (query.isError || !query.data) {
    return <PageError error={query.error} onRetry={() => query.refetch()} />;
  }
  return (
    <DeliveryView
      delivery={query.data}
      notice={notice}
      onNotice={setNotice}
      reload={() => query.refetch()}
    />
  );
}
