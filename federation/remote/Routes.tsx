import type { ExtensionRoutesProps } from "@zerpto/ui/extension";
import { PageContainer } from "@zerpto/ui";
import { HostProvider } from "./host";
import { messages } from "./messages";
import { DeliveriesPage } from "./pages/deliveries-page";
import { DeliveryDetailPage } from "./pages/delivery-detail-page";
import { DeliveryFormPage } from "./pages/delivery-form-page";
import { NotFoundPage } from "./pages/not-found-page";
import type { PageProps } from "./pages/page-props";
import { ReceiptDetailPage } from "./pages/receipt-detail-page";
import { ReceiptFormPage } from "./pages/receipt-form-page";
import { ReceiptsPage } from "./pages/receipts-page";
import { matchRoute } from "./router";
import "./styles.css";

/**
 * The module the host loads (`./Routes`). It runs inside the host's `UiProvider` and extension
 * scope, so it adds neither.
 */
export default function Routes(props: ExtensionRoutesProps) {
  const route = matchRoute(props.path);
  const t = messages[props.locale];
  const page: PageProps = { ...props, t };
  return (
    <HostProvider value={{ ...props, t }}>
      {route.page === "receipts" && <ReceiptsPage />}
      {route.page === "receipt" && <ReceiptDetailPage key={route.id} id={route.id} />}
      {route.page === "receipt-form" && <ReceiptFormPage key={route.id ?? "new"} id={route.id} />}
      {route.page === "deliveries" && <DeliveriesPage />}
      {route.page === "delivery" && <DeliveryDetailPage key={route.id} id={route.id} />}
      {route.page === "delivery-form" && <DeliveryFormPage key={route.id ?? "new"} id={route.id} />}
      {route.page === "not-found" && (
        <PageContainer>
          <NotFoundPage {...page} />
        </PageContainer>
      )}
    </HostProvider>
  );
}
