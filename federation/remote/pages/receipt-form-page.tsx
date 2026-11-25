import { Alert, PageContainer, PageHeader, TextLink } from "@zerpto/ui";
import { useReceipt } from "../api/lookups";
import { NoAccess, PageError, PageSkeleton } from "../components/page-states";
import { ReceiptForm } from "../components/receipt-form";
import { useHost } from "../host";
import { access } from "../permissions";
import { paths } from "../router";

/**
 * `/fulfillment/receipts/new` (no id, `?order=` pre-picks a purchase order) or
 * `/fulfillment/receipts/{id}/edit`. Only a draft can change; a posted or cancelled receipt says
 * so instead of showing the form.
 */
export function ReceiptFormPage({ id }: { id?: string }) {
  const { permissions, t, search } = useHost();
  const { manage } = access(permissions, "purchasing");
  const existing = useReceipt(manage ? id : undefined);

  // Writing needs `manage`; the API checks too.
  if (!manage) return <NoAccess />;
  if (!id) {
    const presetOrder = new URLSearchParams(search).get("order") ?? "";
    // Keyed: another `?order=` on this same page starts a new form.
    return <ReceiptForm key={presetOrder} presetOrder={presetOrder} />;
  }
  if (existing.isPending) return <PageSkeleton />;
  if (existing.isError || !existing.data) {
    return <PageError error={existing.error} onRetry={() => existing.refetch()} />;
  }
  const receipt = existing.data;
  if (receipt.status !== "draft") {
    return (
      <PageContainer>
        <PageHeader title={t.receiptForm.notDraft(receipt.number)} />
        <Alert tone="info">{t.receiptForm.onlyDrafts}</Alert>
        <div className="mt-3">
          <TextLink href={paths.receipt(receipt.id)} variant="secondary">
            {t.common.openDocument}
          </TextLink>
        </div>
      </PageContainer>
    );
  }
  return <ReceiptForm receipt={receipt} />;
}
