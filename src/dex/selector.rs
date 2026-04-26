use ethers::utils::hex;

pub const SWAP_EXACT_TOKENS_FOR_TOKENS: &str = "0x38ed1739";
pub const SWAP_TOKENS_FOR_EXACT_TOKENS: &str = "0x8803dbee";
pub const SWAP_EXACT_ETH_FOR_TOKENS: &str = "0x7ff36ab5";
pub const SWAP_EXACT_TOKENS_FOR_ETH: &str = "0x18cbafe5";
pub const SWAP_TOKENS_FOR_EXACT_ETH: &str = "0x4a25d94a";
pub const SWAP_ETH_FOR_EXACT_TOKENS: &str = "0xfb3bdb41";
pub const SWAP_EXACT_TOKENS_FOR_TOKENS_SUPPORTING_FEE: &str = "0x5c11d795";
pub const SWAP_EXACT_ETH_FOR_TOKENS_SUPPORTING_FEE: &str = "0xb6f9de95";
pub const SWAP_EXACT_TOKENS_FOR_ETH_SUPPORTING_FEE: &str = "0x791ac947";
pub const V3_EXACT_INPUT_SINGLE: &str = "0x04e45aaf";
pub const V3_EXACT_OUTPUT_SINGLE: &str = "0x414bf389";
pub const V3_EXACT_INPUT: &str = "0xb858183f";
pub const V3_EXACT_OUTPUT: &str = "0x09b81346";
pub const UNIVERSAL_ROUTER_EXECUTE: &str = "0x3593564c";

pub fn get_selecotr(input: &ethers::types::Bytes) -> Option<String>{
    if input.0.len() < 4{
        return None;
    }

    Some(format!("0x{}",hex::encode(&input.0[..4])))
}

pub fn selector_name(selector: &str) -> Option<&'static str> {
    match selector {
        SWAP_EXACT_TOKENS_FOR_TOKENS => Some("UniswapV2.swapExactTokensForTokens"),
        SWAP_TOKENS_FOR_EXACT_TOKENS => Some("UniswapV2.swapTokensForExactTokens"),
        SWAP_EXACT_ETH_FOR_TOKENS => Some("UniswapV2.swapExactETHForTokens"),
        SWAP_EXACT_TOKENS_FOR_ETH => Some("UniswapV2.swapExactTokensForETH"),
        SWAP_TOKENS_FOR_EXACT_ETH => Some("UniswapV2.swapTokensForExactETH"),
        SWAP_ETH_FOR_EXACT_TOKENS => Some("UniswapV2.swapETHForExactTokens"),
        SWAP_EXACT_TOKENS_FOR_TOKENS_SUPPORTING_FEE => {
            Some("UniswapV2.swapExactTokensForTokensSupportingFeeOnTransferTokens")
        }
        SWAP_EXACT_ETH_FOR_TOKENS_SUPPORTING_FEE => {
            Some("UniswapV2.swapExactETHForTokensSupportingFeeOnTransferTokens")
        }
        SWAP_EXACT_TOKENS_FOR_ETH_SUPPORTING_FEE => {
            Some("UniswapV2.swapExactTokensForETHSupportingFeeOnTransferTokens")
        }
        V3_EXACT_INPUT_SINGLE => Some("UniswapV3.exactInputSingle"),
        V3_EXACT_OUTPUT_SINGLE => Some("UniswapV3.exactOutputSingle"),
        V3_EXACT_INPUT => Some("UniswapV3.exactInput"),
        V3_EXACT_OUTPUT => Some("UniswapV3.exactOutput"),
        UNIVERSAL_ROUTER_EXECUTE => Some("UniswapUniversalRouter.execute"),
        _ => None,
    }
}


pub fn is_swap(selector: &str) -> bool{
    selector_name(selector).is_some()
}