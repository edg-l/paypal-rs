//! Use the Invoicing API to create, send, and manage invoices.
//!
//! Reference: <https://developer.paypal.com/docs/api/invoicing/v2/>

use std::borrow::Cow;

use serde::{Deserialize, Serialize};

use crate::{
    data::{common::*, invoice::*, orders::InvoiceNumber},
    endpoint::{Endpoint, PagedEndpoint, endpoint, paged, path_segment},
    payload::payload,
};

endpoint! {
    /// Generates the next invoice number that is available to the merchant.
    ///
    /// The next invoice number uses the prefix and suffix from the last invoice number and increments the number by one.
    ///
    /// For example, the next invoice number after `INVOICE-1234` is `INVOICE-1235`.
    POST "/v2/invoicing/generate-next-invoice-number" => InvoiceNumber,
    GenerateInvoiceNumber {
    }
}

endpoint! {
    /// Creates a draft invoice. To move the invoice from a draft to payable state, you must send the invoice.
    POST "/v2/invoicing/invoices" => Invoice,
    CreateDraftInvoice {
        body payload: InvoicePayload,
    }
}

endpoint! {
    /// Shows details for an invoice, by ID.
    GET "/v2/invoicing/invoices/{}" => Invoice,
    GetInvoice {
        path invoice_id: "The invoice id.",
    }
}

endpoint! {
    /// Lists invoices. A page has up to 100 items.
    GET "/v2/invoicing/invoices" => InvoiceList,
    ListInvoices {
        default_query query: PageQuery,
    }
}

paged!(ListInvoices, Invoice, items);

endpoint! {
    /// Deletes a draft or scheduled invoice, by ID. Cancel an invoice that was already sent instead.
    ///
    /// After you delete an invoice, you can no longer use it or show its details. However, you can reuse its invoice number.
    DELETE "/v2/invoicing/invoices/{}" => (),
    DeleteInvoice {
        path invoice_id: "The invoice id.",
    }
}

payload! {
    /// The update invoice query.
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct UpdateInvoiceQuery {
        /// Indicates whether to send the invoice update notification to the recipient.
        pub send_to_recipient: bool,
        /// Indicates whether to send the invoice update notification to the merchant.
        pub send_to_invoicer: bool,
    }
}

/// Fully updates an invoice. In the new version, every field that you omit is removed.
#[derive(Debug, Clone)]
pub struct UpdateInvoice {
    /// The updated invoice object.
    pub invoice: Invoice,
    /// The update invoice query.
    pub query: UpdateInvoiceQuery,
}

impl UpdateInvoice {
    /// New constructor.
    pub fn new(invoice: Invoice, query: UpdateInvoiceQuery) -> Self {
        Self { invoice, query }
    }
}

impl Endpoint for UpdateInvoice {
    type Query = UpdateInvoiceQuery;

    type Body = Invoice;

    type Response = Invoice;

    fn relative_path(&self) -> Cow<'_, str> {
        Cow::Owned(format!("/v2/invoicing/invoices/{}", path_segment(&self.invoice.id)))
    }

    fn method(&self) -> reqwest::Method {
        reqwest::Method::PUT
    }

    fn body(&self) -> Option<Self::Body> {
        Some(self.invoice.clone())
    }

    fn query(&self) -> Option<Self::Query> {
        Some(self.query.clone())
    }
}

endpoint! {
    /// Cancels a sent invoice, by ID, and, optionally, sends a notification about the cancellation to the payer, merchant, and CC: emails.
    POST "/v2/invoicing/invoices/{}/cancel" => (),
    CancelInvoice {
        path invoice_id: "The invoice id.",
        default_body reason: CancelReason,
    }
}

endpoint! {
    /// Sends or schedules an invoice, by ID, to be sent to a customer.
    ///
    /// Returns a link to the sent invoice.
    POST "/v2/invoicing/invoices/{}/send" => LinkDescription,
    SendInvoice {
        path invoice_id: "The invoice id.",
        default_body payload: SendInvoicePayload,
    }
}

endpoint! {
    /// Sends a reminder to the payer about an invoice, by ID.
    POST "/v2/invoicing/invoices/{}/remind" => (),
    RemindInvoice {
        path invoice_id: "The invoice id.",
        default_body payload: SendInvoicePayload,
    }
}

endpoint! {
    /// Records a payment for the invoice.
    ///
    /// If no payment is due, the invoice is marked as PAID. Otherwise, the invoice is marked as PARTIALLY PAID.
    POST "/v2/invoicing/invoices/{}/payments" => PaymentReference,
    RecordInvoicePayment {
        path invoice_id: "The invoice id.",
        body payload: PaymentDetail,
    }
}

endpoint! {
    /// Deletes an external payment that was recorded for an invoice.
    DELETE "/v2/invoicing/invoices/{}/payments/{}" => (),
    DeleteInvoicePayment {
        path invoice_id: "The invoice id.",
        path transaction_id: "The id of the payment or refund that was recorded.",
    }
}

endpoint! {
    /// Records a refund for the invoice.
    ///
    /// If all payments are refunded, the invoice is marked as REFUNDED. Otherwise, the invoice is marked as PARTIALLY REFUNDED.
    POST "/v2/invoicing/invoices/{}/refunds" => RefundReference,
    RecordInvoiceRefund {
        path invoice_id: "The invoice id.",
        body payload: RefundDetail,
    }
}

endpoint! {
    /// Deletes an external refund that was recorded for an invoice.
    DELETE "/v2/invoicing/invoices/{}/refunds/{}" => (),
    DeleteInvoiceRefund {
        path invoice_id: "The invoice id.",
        path transaction_id: "The id of the payment or refund that was recorded.",
    }
}

endpoint! {
    /// Searches invoices. The query selects the page.
    POST "/v2/invoicing/search-invoices" => InvoiceList,
    SearchInvoices {
        default_query query: PageQuery,
        default_body search: InvoiceSearch,
    }
}

paged!(SearchInvoices, Invoice, items);

/// Makes a QR code with which the payer opens an invoice, by ID. The invoice has to be sent before.
#[derive(Debug, Clone)]
pub struct GenerateInvoiceQrCode {
    /// The invoice id.
    pub invoice_id: String,
    /// The size and the target.
    pub params: QrCodeParams,
}

impl GenerateInvoiceQrCode {
    /// New constructor.
    pub fn new(invoice_id: impl ToString) -> Self {
        Self {
            invoice_id: invoice_id.to_string(),
            params: QrCodeParams::default(),
        }
    }

    /// Sets the size and the target.
    pub fn params(mut self, params: QrCodeParams) -> Self {
        self.params = params;
        self
    }
}

impl Endpoint for GenerateInvoiceQrCode {
    type Query = ();

    type Body = QrCodeParams;

    type Response = QrCode;

    fn relative_path(&self) -> Cow<'_, str> {
        let id = path_segment(&self.invoice_id);
        format!("/v2/invoicing/invoices/{id}/generate-qr-code").into()
    }

    fn method(&self) -> reqwest::Method {
        reqwest::Method::POST
    }

    fn body(&self) -> Option<Self::Body> {
        Some(self.params.clone())
    }

    /// Reads the image from a multipart form, in which it is a part in base64.
    fn read(body: &[u8]) -> Result<Self::Response, serde_json::Error> {
        use base64::{Engine, engine::general_purpose::STANDARD};
        use serde::de::Error;

        let text = std::str::from_utf8(body).map_err(Error::custom)?;
        let (_, part) = text
            .split_once("\r\n\r\n")
            .ok_or_else(|| Error::custom("the response has no image"))?;
        let image = part.split("\r\n").next().unwrap_or_default();
        let png = STANDARD.decode(image).map_err(Error::custom)?;
        Ok(QrCode { png })
    }
}

endpoint! {
    /// Lists the templates for invoices.
    GET "/v2/invoicing/templates" => TemplateList,
    ListInvoiceTemplates {
        default_query query: PageQuery,
    }
}

impl PagedEndpoint for ListInvoiceTemplates {
    type Item = InvoiceTemplate;

    fn first_page(mut self) -> Self {
        self.query.page = Some(1);
        self
    }

    fn next_page(mut self, response: Self::Response) -> (Vec<Self::Item>, Option<Self>) {
        let has_next = response.links.iter().any(|link| link.rel.as_deref() == Some("next"));
        self.query.page = self.query.page.map(|page| page + 1);
        (response.templates, has_next.then_some(self))
    }
}

endpoint! {
    /// Creates a template for invoices.
    POST "/v2/invoicing/templates" => InvoiceTemplate,
    CreateInvoiceTemplate {
        body payload: TemplatePayload,
    }
}

endpoint! {
    /// Shows a template, by ID.
    GET "/v2/invoicing/templates/{}" => InvoiceTemplate,
    GetInvoiceTemplate {
        path template_id: "The id of the template.",
    }
}

endpoint! {
    /// Replaces a template, by ID.
    PUT "/v2/invoicing/templates/{}" => InvoiceTemplate,
    UpdateInvoiceTemplate {
        path template_id: "The id of the template.",
        body payload: TemplatePayload,
    }
}

endpoint! {
    /// Deletes a template, by ID.
    DELETE "/v2/invoicing/templates/{}" => (),
    DeleteInvoiceTemplate {
        path template_id: "The id of the template.",
    }
}
