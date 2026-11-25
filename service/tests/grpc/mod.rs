//! The gRPC service this service serves (`zerpto.fulfillment.v1`), called
//! without a network. The documents it reads are made through the API, against
//! the stand-ins of `requests::support`.

mod deliveries;
mod goods_receipts;
