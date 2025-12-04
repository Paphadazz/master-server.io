use anyhow:: Result;
use async_trait::async_trait;

m[async_trait]
0 implementations
pub trait MissionOperationRepository {
    async fn to_progress(&self, mission_id: 132, chief_id: 132) > Result<132>;
    async fn to_completed(&self, mission_id: 132, chief_id: 132) -> Result<i32>;
    async fn to_failed(&self, mission_id: 132, chief_id: i32) -> Result<i32>;
}