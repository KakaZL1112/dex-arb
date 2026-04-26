use ethers::abi::{decode, ParamType};
use ethers::types::{Address, U256};

pub struct SwapExactTokens {
    pub amount_in: U256,
    pub amount_out_min: U256,
    pub path: Vec<Address>,
}