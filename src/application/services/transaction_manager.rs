use anyhow::Result;
use async_trait::async_trait;

#[async_trait]
pub trait TransactionManager: Send + Sync {

    async fn execute<F, T>(
        &self,
        operation: F,
    ) -> Result<T>
    where
        F: Send,
        T: Send;
}