//! AI Trading Strategies
//!
//! Machine learning and reinforcement learning based trading strategies

pub mod lstm_predictor;
pub mod dqn_agent;
pub mod momentum;
pub mod options;

pub use lstm_predictor::{
    LSTMPredictor, TrainingData, TrainingMetrics, PredictionResult
};
pub use dqn_agent::{
    DQNTradingAgent, TradingEnv, TradingAction, Experience, TrainingStats, EnvState
};
pub use momentum::{
    MomentumStrategy, Signal, Confidence, Recommendation, MomentumIndicator
};
pub use options::{
    OptionsEngine, OptionContract, OptionType, PositionSide, Greeks,
    OptionsRecommendation
};
