# Fulfillment frontend

The pluggable frontend of the fulfillment service: a first-party extension for the web app
(`web.app`) to load at run time. The theme and components come from [`@zerpto/ui`](../../web.ui).
The backend is in [`../service`](../service).

It has the screens for goods receipts and deliveries, in English and Bahasa Indonesia, laid out as
the design in `web.app` (`/dummy/gr`, `/dummy/sales/deliveries`) with the document kit of
`@zerpto/ui`. The manifest declares the permissions `purchasing.*` (receipts) and `sales.*`
(deliveries) and one menu entry for each list.

| Route                               | Page                                                           |
| ----------------------------------- | -------------------------------------------------------------- |
| `/fulfillment`                      | Same as `/fulfillment/receipts`                                |
| `/fulfillment/receipts`             | Goods receipts: all, draft, to bill, billed                    |
| `/fulfillment/receipts/new`         | New receipt; `?order=<po id>` pre-picks a purchase order       |
| `/fulfillment/receipts/{id}`        | One receipt as a document page; cancel a draft                 |
| `/fulfillment/receipts/{id}/edit`   | Edit a draft; save it or post it                               |
| `/fulfillment/deliveries`           | Deliveries: all, draft                                         |
| `/fulfillment/deliveries/new`       | New delivery; `?order=<so id>` pre-picks a sales order         |
| `/fulfillment/deliveries/{id}`      | One delivery as a document page; post a draft                  |
| `/fulfillment/deliveries/{id}/edit` | A draft in the form; saving is off (no `PATCH` for deliveries) |

`?order=<id>` on either list narrows it to one order.

## Links from an order (`?order=`)

The agreed way for another extension (the order screens) to start a receipt or a delivery:

1. Read `GET /v1/iam/menu` and find the entry `zerpto.fulfillment.goods-receipts` (purchase order)
   or `zerpto.fulfillment.deliveries` (sales order). No entry means the extension is not enabled or
   the user cannot read it.
2. Offer the action only when the user also holds `zerpto.fulfillment.purchasing.manage` or
   `zerpto.fulfillment.sales.manage`: the menu keeps `create_route` for a user who may only read.
3. Navigate to `<create_route>?order=<id>`, the order's id as the order REST API gives it
   (`po-...` or `so-...`). The paths are not part of the agreement: take them from the menu.

The new form then locks that order, takes the vendor or customer from it and fills each stocked
line with what is still to come (worked out from the posted receipts or deliveries). It says so
instead of showing the form when the order is unknown or unreadable, not open (purchase orders:
`approved`, `partially_received`; sales orders: `confirmed`, `partially_delivered`) or has nothing
left, and shows "no access" without `.manage`. A changed `?order=` starts a new form. Saving
replaces the form in the history with the new document, so "back" returns to the order.

The way back, from a receipt or delivery to its order: the order step of the flow bar links to
`<route>/<prefixed order id>`, with `route` from the menu entry `zerpto.order.purchase-orders` or
`zerpto.order.sales-orders` of `GET /v1/iam/menu`. Without that entry (the order extension is not
enabled or the user may not read the orders), or while the menu loads or cannot be read, the step
has no link. `<route>/<id>` is a convention between the two extensions, not part of any contract.

## Links to invoicing

The Invoice step of a delivery and the Bill step of a goods receipt show that document's invoices or
bills, void ones left out: `GET /v1/ar/invoices?delivery_id=<dn-...>` and
`GET /v1/ap/invoices?goods_receipt_id=<gr-...>`, narrowed by customer or vendor, and checked again
here by the lines, as an older invoicing service ignores the filter. The pages are those of the menu
entries `zerpto.invoicing.invoices` and `zerpto.invoicing.bills`: `<route>/<id>` for one document and
`<route>?delivery=<dn-...>` or `<route>?receipt=<gr-...>` for the list. These are conventions between
the two extensions. Without `zerpto.invoicing.ar.read` or `ap.read` (`.manage` also reads), without
the entry, or while or after a failed load, the step is off and says nothing about what exists.

"Create invoice" (posted delivery) goes to `<create_route>?order=<so-...>&delivery=<dn-...>`, "Create
bill" (posted receipt) to `<create_route>?receipt=<gr-...>`. Each shows only with `.manage`, a
`create_route`, and a loaded answer that no invoice or bill, drafts included, covers the document.
Invoicing's form takes a delivery only for a user who may also read sales orders and deliveries.

## Links to payment

The Payment step of a saved delivery or goods receipt shows the posted payments on its invoices or
bills, keeping the allocations to those documents, each payment once with the amount it put on them:

| Flow          | Read (every page)                                       | A payment's page        |
| ------------- | ------------------------------------------------------- | ----------------------- |
| Delivery      | `GET /v1/ar/payments?customer_id=<cus-...>`             | `/payment/ar/<rcp-...>` |
| Goods receipt | `GET /v1/ap/payments?vendor_id=<vnd-...>&status=posted` | `/payment/ap/<id>`      |

A payment applies to an invoice or bill, which may cover other deliveries or receipts too: nothing is
split between them. A down payment on an order that is applied to none of those documents is not shown.
The step is done when each invoice or bill has nothing left to pay (so lines not invoiced or billed yet
do not count), partial when something is paid. The pages are a convention between the two extensions.
Without `zerpto.payment.ar.read` or `ap.read` (`.manage` also reads), or while the invoices, bills or
payments cannot be read, the step is off.

The API has no `GET /v1/sales/deliveries/{id}`, so the delivery pages take the delivery from what the
list already loaded, or else page through `GET /v1/sales/deliveries` until they find it
(`useDelivery` in `remote/api/lookups.ts`). It is a gap in the contract, to be replaced by that call
once it exists.

**`web.app` cannot load it yet.** See [How the web app finds it](#how-the-web-app-finds-it).

One **Next.js 16** app serves everything on **one port, 3010**:

| URL                                         | What                                                |
| ------------------------------------------- | --------------------------------------------------- |
| <http://localhost:3010/>                    | Index page listing these URLs                       |
| <http://localhost:4010/manifest.yaml>       | The extension's manifest                            |
| <http://localhost:3010/mf/mf-manifest.json> | Module Federation manifest, the manifest's `remote` |
| `http://localhost:3010/mf/static/...`       | Remote entry, chunks and stylesheets                |

Next.js cannot expose Module Federation modules itself, so the federated UI in `remote/` is built
by **Rsbuild** (Module Federation 2.0) into `public/mf/`, which Next.js serves as static files. That
output is generated and gitignored.

The contract between host and extension (props, shared libraries, CSS scoping) is defined in
`web.ui`: read [its README](../../web.ui/README.md) and `src/extension.ts`. It is not repeated here.

## What the pages show

Only what the APIs return. Where the design has something no API serves, it is drawn off with the
small "Soon" badge (`remote/components/soon.tsx`) or left out, never filled with made-up values;
`../todo.md` lists every case and what unblocks it. The new forms start with a large party picker
(vendor, customer), then the source; `?order=<id>` on a new form locks the source and shows the flow
bar with the new document as the pending step. Edit pages are the same layout, drafts only, with
the party and sources read only. Steps and links into other services stay visible but off.

- Amounts are not on any document of this service. They are the order line's `line_subtotal` (and
  `line_tax`) shared out by quantity, in exact decimals (`remote/lib/order-value.ts`).
- "Received before", "Still to come" and "Remaining" are worked out from the posted receipts or
  deliveries, not from the order's `received_quantity` or `delivered_quantity`, which the order
  service does not update yet.
- A receipt's vendor, warehouse and orders come embedded (`?include=`). When another service cannot
  answer (`503`), the receipt is read without them and each is read on its own.
- Receipt files (delivery note, goods photos) are "coming soon": nothing can be picked or uploaded,
  and posting needs no file. The service has the upload routes off until relay can store files.

## Set up and run

Needs Node 22.12 or later and pnpm.

`@zerpto/ui` is either the local folder (`"link:../../web.ui"`, local development) or GitHub
(`"git+https://github.com/zerpto/web-ui.git#semver:~0.1.1"`, release). Switching means editing that line in
`package.json` and running `pnpm install`. The git form needs access to the private repository (a git credential or
token that can read it); the Docker build gets it with the `GIT_AUTH_TOKEN` secret, like `zerpto-core`. The tag must
contain the document kit (`DocumentPage`, `FlowBar`). Nothing has to be built in `web.ui`: its `exports` point at `src/`, which Rsbuild
compiles with this app. `web.ui` needs its own `pnpm install` (its React and Headless UI come from
there only for type checks; `resolve.dedupe` in `rsbuild.config.ts` and the `react` paths in
`tsconfig.remote.json` keep one copy). For the Docker build, see the [root README](../README.md#docker).

```bash
pnpm install
pnpm dev                      # for web.app, http://localhost:3010
pnpm dev:standalone           # alone, with a mock host, same address
pnpm build && pnpm start      # production
```

| Command                                       | What                                                               |
| --------------------------------------------- | ------------------------------------------------------------------ |
| `pnpm dev`                                    | Builds the remote, rebuilds it on change, and runs `next dev`      |
| `pnpm build`                                  | `public/mf/` (Rsbuild), then `next build`                          |
| `pnpm start`                                  | `next start` on what `pnpm build` made                             |
| `pnpm dev:standalone`                         | Rsbuild dev server with the mock host                              |
| `pnpm build:standalone`, `preview:standalone` | The mock host as a static site in `dist-standalone/`, and serve it |
| `pnpm typecheck`, `pnpm format:check`         | Checks                                                             |

- The remote is **always a production build**, so a `next dev` and a production web app can both
  load it. There is no hot reload inside the web app: after a change under `remote/`, reload the
  page. Use the standalone run for hot reload.
- The servers use the same port, so run one at a time. `pnpm dev` and `pnpm build` also write the
  same folders; run `pnpm build` again before `pnpm start`.
- Rsbuild prints a Module Federation warning that CORS options are not set. With `pnpm dev`, CORS
  is set in `proxy.ts`, not by an Rsbuild server.

### Standalone mock host

`remote/standalone/` stands in for the web app, with switches for language and dark mode. It passes
every permission the manifest declares (and invoicing's `ar.manage` and `ap.manage` and payment's
`ar.read` and `ap.read`, for their steps and buttons), and its platform API (`mock-api.ts`) answers with canned
receipts, deliveries, vendors, customers, warehouses, items, orders, invoices and payments kept in
memory. It runs on
Rsbuild alone, without Next.js. It is never part of the build for the host, and `dist-standalone/`
must never be deployed for the web app.

## Settings

The port is `port` in [`extension.json`](extension.json). Override it with the `PORT` environment
variable (`PORT=3114 pnpm dev`), not in `.env`. The rest is in [`.env.example`](.env.example),
read when the server starts (no rebuild needed):

| Variable        | Default                   | What                                                                              |
| --------------- | ------------------------- | --------------------------------------------------------------------------------- |
| `EXTENSION_URL` | `http://localhost:<port>` | Public address of this app. The backend reads it too, for the manifest's `remote` |
| `WEB_APP_URL`   | `http://localhost:3000`   | The one origin allowed (CORS) to load the remote                                  |

## How the web app finds it

`fulfillment` is a first-party extension, not a core one: it is registered in IAM with the address of its `manifest.yaml` (`POST /v1/iam/extensions`, then approved) and each company enables it. Nothing registers it yet. The backend serves the manifest at `/manifest.yaml`; the file is `../manifest.yaml`.

### The web app's way to the page

Done through the manifest's menu entries (`/fulfillment/receipts` under Purchases,
`/fulfillment/deliveries` under Sales): `web.app` loads an extension for a path only when a menu
entry of its manifest owns that path (`web.app/src/lib/extension-routes.ts`). Not yet checked end to
end, as nothing registers the extension yet.

### Calls to other services

The screens read other services through the host's `apiFetch`, never their data directly: vendors
and customers (`/v1/partner/...`), warehouses (`/v1/inventory/warehouses`), items
(`/v1/catalog/items`) and purchase and sales orders (`/v1/purchasing/orders`, `/v1/sales/orders`).
The list is in `Service dependencies` of the [service README](../service/README.md). Outside the flow bar, order numbers are shown as text, not links.

## Layout

```
extension.json              key, route, port
app/page.tsx                index page
proxy.ts                    CORS for /mf/*
lib/config.ts               public URL and web app origin
rsbuild.config.ts           builds remote/ into public/mf/, or the standalone mock host
scripts/run.mjs             runs the processes of pnpm dev and pnpm start
remote/Routes.tsx           the exposed module: page switch
remote/router.ts            app paths and path matching
remote/host.tsx             the host's props and texts, as a context
remote/permissions.ts       which controls the user may see
remote/messages.ts          every text, en and id
remote/api/                 typed calls (`client.ts`), lookups of other services, list paging
remote/lib/                 decimals (no floats), order values, dates, sorting, idempotency keys
remote/components/          receipt and delivery forms and views, their flow bars, the party line,
                            what is not available yet, badges
remote/pages/               one file per page
remote/hosted.ts            entry of the build for the host
remote/standalone/          mock host (never part of the hosted build)
```

## Writing pages

- `Routes` receives the whole pathname in `path`. Add a page in `router.ts` and `Routes.tsx`.
- Navigate with the `Link` and `navigate` props, never `window.location`.
- Do not add a `UiProvider` or `ExtensionScope` outside `remote/standalone/`: the host provides both.
- Call the platform API with the `apiFetch` prop only. Do not set `Authorization`. Show failures
  with `QueryError`. A new endpoint also needs a canned answer in `remote/standalone/mock-api.ts`.
- Permissions only hide controls; the service enforces access.
- Every text goes in `messages.ts` in both languages.
- The host's React and `@zerpto/ui` are used at run time, whatever versions are installed here.
- A portal you render yourself needs `useExtensionScope()`; see the `web.ui` README for this and the
  other CSS rules.

## Deploy

Run `pnpm build`, then `pnpm start` with `EXTENSION_URL=https://<public address>` and
`WEB_APP_URL=<web app origin>`. Don't let a proxy or CDN cache `mf-manifest.json` and
`manifest.yaml` for long; the files under `mf/static/` carry content hashes.
