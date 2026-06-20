use solana_program::{
    account_info::{AccountInfo, next_account_info},
    entrypoint,
    entrypoint::ProgramResult,
    program::invoke_signed,
    program_error::ProgramError,
    pubkey::Pubkey,
    rent::Rent,
};
use solana_system_interface::instruction::create_account;

entrypoint!(process_instruction);

fn process_instruction(
    progam_id: &Pubkey,
    accounts: &[AccountInfo],
    _instruction_data: &[u8],
) -> ProgramResult {
    let mut iter = accounts.iter();
    let userAcc = next_account_info(&mut iter).map_err(|_| ProgramError::InvalidArgument)?;
    let pdaAcc = next_account_info(&mut iter).map_err(|_| ProgramError::InvalidArgument)?;
    let _systemAcc = next_account_info(&mut iter).map_err(|_| ProgramError::InvalidArgument)?;

    // check pda is correctly
    let (pda, bump) = Pubkey::find_program_address(&[b"client", userAcc.key.as_ref()], &progam_id);

    if pda != *pdaAcc.key {
        return Err(ProgramError::InvalidSeeds);
    }

    let rent = Rent::default();
    let lamports = rent.minimum_balance(4);

    //    create_account_ix
    let ix = create_account(userAcc.key, pdaAcc.key, lamports, 4, progam_id);

    let signer_seeds = &[b"client1", userAcc.key.as_ref(), &[bump]];

    invoke_signed(&ix, accounts, &[signer_seeds])?;

    Ok(())
}
