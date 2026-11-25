import { useState } from "react";
import { RECEIPT_INCLUDE } from "../api/client";
import { useReceipt } from "../api/lookups";
import { NoAccess, PageError, PageSkeleton } from "../components/page-states";
import { ReceiptView } from "../components/receipt-view";
import { useHost } from "../host";
import { access } from "../permissions";

/**
 * `/fulfillment/receipts/{id}`: one goods receipt as a document page. Ported from `ReceiptDetail`
 * of `web.app`, laid out with the document kit of `@zerpto/ui`.
 */
export function ReceiptDetailPage({ id }: { id: string }) {
  const { permissions } = useHost();
  const { read } = access(permissions, "purchasing");
  const query = useReceipt(read ? id : undefined, RECEIPT_INCLUDE);
  const [notice, setNotice] = useState<string | null>(null);
  if (!read) return <NoAccess />;
  if (query.isPending) return <PageSkeleton />;
  if (query.isError || !query.data) {
    return <PageError error={query.error} onRetry={() => query.refetch()} />;
  }
  return (
    <ReceiptView
      receipt={query.data}
      notice={notice}
      onNotice={setNotice}
      reload={() => query.refetch()}
    />
  );
}
