import { Alert, PageContainer, PageHeader, TextLink } from "@zerpto/ui";
import { useDelivery } from "../api/lookups";
import { DeliveryForm } from "../components/delivery-form";
import { NoAccess, PageError, PageSkeleton } from "../components/page-states";
import { useHost } from "../host";
import { access } from "../permissions";
import { paths } from "../router";
import { DeliveryNotFound } from "./delivery-detail-page";

/**
 * `/fulfillment/deliveries/new` (`?order=` pre-picks the sales order) or
 * `/fulfillment/deliveries/{id}/edit` (drafts; saving is off, the API has no `PATCH`).
 */
export function DeliveryFormPage({ id }: { id?: string }) {
  const { permissions, search } = useHost();
  // Writing needs `manage`; the API checks too.
  if (!access(permissions, "sales").manage) return <NoAccess />;
  if (id) return <EditLoader id={id} />;
  const presetOrder = new URLSearchParams(search).get("order") ?? "";
  // Keyed: another `?order=` on this same page starts a new form.
  return <DeliveryForm key={presetOrder} presetOrder={presetOrder} />;
}

function EditLoader({ id }: { id: string }) {
  const { t } = useHost();
  const query = useDelivery(id);
  if (query.isPending) return <PageSkeleton />;
  if (query.error?.status === 404) return <DeliveryNotFound />;
  if (query.isError || !query.data) {
    return <PageError error={query.error} onRetry={() => query.refetch()} />;
  }
  const delivery = query.data;
  if (delivery.status !== "draft") {
    return (
      <PageContainer>
        <PageHeader title={t.deliveryForm.notDraft(delivery.number)} />
        <Alert tone="info">{t.deliveryForm.onlyDrafts}</Alert>
        <div className="mt-3">
          <TextLink href={paths.delivery(delivery.id)} variant="secondary">
            {t.common.openDocument}
          </TextLink>
        </div>
      </PageContainer>
    );
  }
  return <DeliveryForm delivery={delivery} />;
}
