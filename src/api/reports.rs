//! Search the transactions of your account, and read its balances.
//!
//! Reference: <https://developer.paypal.com/docs/api/transaction-search/v1/>

use crate::data::reports::*;
use crate::endpoint::{PagedEndpoint, endpoint, next_number};

endpoint! {
    /// Searches the transactions of up to 31 days.
    GET "/v1/reporting/transactions" => TransactionReport,
    SearchTransactions {
        query query: TransactionSearch,
    }
}

impl PagedEndpoint for SearchTransactions {
    type Item = TransactionDetail;

    fn first_page(mut self) -> Self {
        self.query.page = Some(1);
        self
    }

    fn next_page(mut self, response: Self::Response) -> (Vec<Self::Item>, Option<Self>) {
        let items = response.transaction_details;
        self.query.page = next_number(self.query.page, items.len(), response.total_pages);
        (items, self.query.page.is_some().then_some(self))
    }
}

endpoint! {
    /// Shows the balances of your account.
    GET "/v1/reporting/balances" => BalanceReport,
    ListBalances {
        default_query query: BalanceQuery,
    }
}
