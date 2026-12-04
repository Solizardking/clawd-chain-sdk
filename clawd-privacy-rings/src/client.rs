//! Blocking HTTP client (feature `http`). Errors never include the request
//! URL, so the API key cannot leak through them.

use {
    crate::{methods::*, rpc, types::*, Endpoint, SprError},
    std::time::Duration,
};

/// Blocking Privacy Rings client.
#[derive(Debug, Clone)]
pub struct SprClient {
    endpoint: Endpoint,
    http: reqwest::blocking::Client,
}

impl SprClient {
    /// Client with a 30 s timeout.
    pub fn new(endpoint: Endpoint) -> Result<Self, SprError> {
        let http = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| SprError::Transport(e.without_url().to_string()))?;
        Ok(Self { endpoint, http })
    }

    /// The endpoint.
    pub fn endpoint(&self) -> &Endpoint {
        &self.endpoint
    }

    /// Calls any method.
    pub fn call<M: Method>(&self, params: &M::Params) -> Result<M::Result, SprError> {
        let body = rpc::request_body::<M>("1", params)?;
        let resp = self
            .http
            .post(self.endpoint.url_for(M::NAME))
            .json(&body)
            .send()
            .map_err(|e| SprError::Transport(e.without_url().to_string()))?;
        let status = resp.status().as_u16();
        let bytes = resp
            .bytes()
            .map_err(|e| SprError::Transport(e.without_url().to_string()))?;
        rpc::parse_response::<M>(status, &bytes)
    }

    pub fn get_encrypted_utxos_by_tags(
        &self,
        p: &GetEncryptedUtxosByTagsParams,
    ) -> Result<Page<EncryptedUtxoGroup>, SprError> {
        self.call::<GetEncryptedUtxosByTags>(p)
    }

    pub fn get_shielded_transactions_by_tags(
        &self,
        p: &GetShieldedTransactionsByTagsParams,
    ) -> Result<Page<ShieldedTransactionGroup>, SprError> {
        self.call::<GetShieldedTransactionsByTags>(p)
    }

    pub fn get_shielded_transactions_by_signature(
        &self,
        p: &GetShieldedTransactionsBySignatureParams,
    ) -> Result<ShieldedTransactionsBySignature, SprError> {
        self.call::<GetShieldedTransactionsBySignature>(p)
    }

    pub fn get_shielded_transactions_by_nullifiers(
        &self,
        p: &GetShieldedTransactionsByNullifiersParams,
    ) -> Result<Page<ShieldedTransactionGroup>, SprError> {
        self.call::<GetShieldedTransactionsByNullifiers>(p)
    }

    pub fn get_merkle_proofs(&self, p: &TreeLeavesParams) -> Result<Proofs<MerkleProof>, SprError> {
        self.call::<GetMerkleProofs>(p)
    }

    pub fn get_non_inclusion_proofs(
        &self,
        p: &TreeLeavesParams,
    ) -> Result<Proofs<NonInclusionProof>, SprError> {
        self.call::<GetNonInclusionProofs>(p)
    }

    pub fn get_user_records(&self, p: &GetUserRecordsParams) -> Result<UserRecords, SprError> {
        self.call::<GetUserRecords>(p)
    }

    /// Follows `paginationToken` until it is `None` or `max_pages` pages
    /// were read. Returns the pages in order; the last page's
    /// `context.slot` is the resume point for an uncapped read.
    pub fn collect_pages<M, T>(
        &self,
        mut params: M::Params,
        max_pages: usize,
    ) -> Result<Vec<Page<T>>, SprError>
    where
        M: Method<Result = Page<T>>,
        M::Params: Paginated,
    {
        let mut pages = Vec::new();
        while pages.len() < max_pages {
            let page = self.call::<M>(&params)?;
            let next = page.pagination_token.clone();
            pages.push(page);
            match next {
                Some(t) => params.set_pagination_token(Some(t)),
                None => break,
            }
        }
        Ok(pages)
    }
}
