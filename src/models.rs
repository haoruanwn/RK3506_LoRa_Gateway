// 存放核心数据结构，比如 SensorData
#[derive(Debug, Clone)]
pub struct SensorData {
    pub timestamp: String,
    pub node_id: String,
    pub temperature: Option<f32>, // 温度，单位摄氏度
    pub humidity: Option<f32>,     // 空气湿度，单位百分比
    pub wetness: Option<f32>,      // 土壤湿润度，单位百分比
}