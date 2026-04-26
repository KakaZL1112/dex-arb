use ethers::{providers::{Middleware, Provider, StreamExt, Ws}, types::Transaction, utils::hex};
use anyhow::Result;
use tokio::time::{Duration, Instant};

use crate::dex::selector::{get_selecotr, is_swap, selector_name};


pub struct SwapDetails{
    pub transaction_d: Vec<Transaction>,
}

impl SwapDetails {
    pub fn new() -> Self {
        Self {
            transaction_d: Vec::new(),
        }
    }
}

async fn fetch_pending_tx_with_retry(
    provider: &Provider<Ws>,
    tx_hash: ethers::types::H256,
) -> Result<Option<ethers::types::Transaction>> {
    // 某些节点在 pending hash 推送后，完整交易对象会有几十毫秒延迟。
    for _ in 0..3 {
        if let Some(tx) = provider.get_transaction(tx_hash).await? {
            return Ok(Some(tx));
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    Ok(None)
}

/// 启动 mempool 监听流程：
/// 1) 订阅节点推送的 pending 交易哈希；
/// 2) 对每个哈希再请求一次完整交易内容；
/// 3) 将交易详情输出到控制台（当前仅用于调试/观察）。
pub async fn start(provider:Provider<Ws>) -> Result<()>{
    // 节流窗口：限制处理频率，避免日志刷屏。
    let throttle_window = Duration::from_millis(1);
    let mut last_processed_at: Option<Instant> = None;

    // 向节点建立 pending tx 订阅。
    // 该订阅流返回的是“交易哈希”，而不是完整交易对象。
    let mut stream = provider.subscribe_pending_txs().await?;

    // 持续消费订阅流：
    // - 当节点持续推送时循环会一直运行；
    // - 当流结束（例如连接断开）时，next() 返回 None，循环退出。
    while let Some(tx_hash) = stream.next().await{
        // 若距离上次处理不足节流窗口，则跳过本次哈希，继续等待后续事件。
        if let Some(last) = last_processed_at {
            if last.elapsed() < throttle_window {
                continue;
            }
        }
        // println!("GET-SUB success!");
        if let Some(tx) = fetch_pending_tx_with_retry(&provider, tx_hash).await?{
            // 记录本次实际处理时间，作为下一次节流判断基准。
            last_processed_at = Some(Instant::now());
            if let Some(selector) = get_selecotr(&tx.input){
                if is_swap(&selector){    
                    println!("---------------------");
                    println!("hash:{}", tx.hash);
                    println!("from:{}",tx.from);
                    println!("to:{:?}",tx.to);
                    println!("selector:{}", selector);
                    println!("method:{}", selector_name(&selector).unwrap_or("unknown"));
                    println!("value:{}",tx.value);
                    println!("gas:{}",tx.gas);
                    println!("gas_price:{:?}", tx.gas_price);
                    println!("max_fee_per_gas:{:?}", tx.max_fee_per_gas);
                    println!("max_priority_fee_per_gas:{:?}", tx.max_priority_fee_per_gas);
                    println!("nonce:{}", tx.nonce);
                    println!("input:0x{}",hex::encode(&tx.input));
                }
            }
        }
    }

    // 流正常结束时返回 Ok。
    Ok(())
}