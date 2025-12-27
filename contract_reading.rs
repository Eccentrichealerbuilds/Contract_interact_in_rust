use alloy::primitives::address;
use alloy::sol;
use std::error::Error;
use alloy::providers::ProviderBuilder;


sol!{
	#[derive(Debug)]
	#[sol(rpc)]
	contract MessageBoard {
		function GAME_ROLE() external view returns(bytes32);
	}
}
 
#[tokio::main]
pub async fn contract_read()-> eyre::Result<(), Box< dyn Error>>{
	let address_me = address!("0x5EE15251C47e60769F2E63605d4323ba54c07983") ;
	let contract = address!("0xceCBFF203C8B6044F52CE23D914A1bfD997541A4");
	let rpc = "https://testnet-rpc.monad.xyz";
	let provider = ProviderBuilder::new().connect(rpc).await?;
	
	
	
	let instance = MessageBoard::new(contract, provider);
	
	let messages = instance.GAME_ROLE().call().await?;
	
	
	println!("messages: {messages}");
	
	
	
	Ok(())
}
