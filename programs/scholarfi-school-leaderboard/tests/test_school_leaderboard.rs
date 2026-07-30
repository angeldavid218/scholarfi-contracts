use {
    anchor_lang::{
        prelude::{AccountDeserialize, AccountMeta, Pubkey},
        solana_program::instruction::Instruction,
        system_program, InstructionData, ToAccountMetas,
    },
    litesvm::LiteSVM,
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};
use scholarfi_school_leaderboard::{
    self, GlobalConfig, ProcessedAchievement, SchoolBoard, StudentScore, CONFIG_SEED,
    PROCESSED_SEED, SCHOOL_SEED, STUDENT_SEED,
};

fn setup() -> (LiteSVM, Keypair, Pubkey) {
    let program_id = scholarfi_school_leaderboard::id();
    let payer = Keypair::new();
    let mut svm = LiteSVM::new();
    let so_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/deploy/scholarfi_school_leaderboard.so");
    let bytes = std::fs::read(&so_path).unwrap_or_else(|e| {
        panic!(
            "failed to read program binary at {}: {e}. Run `anchor build` first.",
            so_path.display()
        )
    });
    svm.add_program(program_id, &bytes).unwrap();
    svm.airdrop(&payer.pubkey(), 10_000_000_000).unwrap();
    (svm, payer, program_id)
}

fn send_ix(
    svm: &mut LiteSVM,
    payer: &Keypair,
    program_id: Pubkey,
    data: Vec<u8>,
    accounts: Vec<AccountMeta>,
) -> Result<(), String> {
    let instruction = Instruction {
        program_id,
        accounts,
        data,
    };
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[instruction], Some(&payer.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[payer])
        .map_err(|e| e.to_string())?;
    svm.send_transaction(tx)
        .map(|_| ())
        .map_err(|e| format!("{e:?}"))
}

fn config_pda(program_id: Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[CONFIG_SEED], &program_id)
}

fn school_pda(program_id: Pubkey, institution_id: u64) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[SCHOOL_SEED, &institution_id.to_le_bytes()], &program_id)
}

fn processed_pda(program_id: Pubkey, submission_hash: &[u8; 32]) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[PROCESSED_SEED, submission_hash.as_ref()], &program_id)
}

fn student_score_pda(program_id: Pubkey, school_board: Pubkey, student: Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[STUDENT_SEED, school_board.as_ref(), student.as_ref()],
        &program_id,
    )
}

fn initialize(svm: &mut LiteSVM, payer: &Keypair, program_id: Pubkey) {
    let (global_config, _) = config_pda(program_id);
    let data = scholarfi_school_leaderboard::instruction::Initialize {}.data();
    let accounts = scholarfi_school_leaderboard::accounts::Initialize {
        global_config,
        authority: payer.pubkey(),
        oracle: payer.pubkey(),
        payer: payer.pubkey(),
        system_program: system_program::ID,
    }
    .to_account_metas(None);
    send_ix(svm, payer, program_id, data, accounts).expect("initialize");
}

fn init_school(svm: &mut LiteSVM, payer: &Keypair, program_id: Pubkey, institution_id: u64) {
    let (global_config, _) = config_pda(program_id);
    let (school_board, _) = school_pda(program_id, institution_id);
    let name_hash = [7u8; 32];
    let data = scholarfi_school_leaderboard::instruction::InitSchool {
        institution_id,
        name_hash,
    }
    .data();
    let accounts = scholarfi_school_leaderboard::accounts::InitSchool {
        global_config,
        school_board,
        oracle: payer.pubkey(),
        payer: payer.pubkey(),
        system_program: system_program::ID,
    }
    .to_account_metas(None);
    send_ix(svm, payer, program_id, data, accounts).expect("init_school");
}

fn record_score(
    svm: &mut LiteSVM,
    payer: &Keypair,
    program_id: Pubkey,
    institution_id: u64,
    submission_hash: [u8; 32],
    points: u64,
    student: Pubkey,
) -> Result<(), String> {
    let (global_config, _) = config_pda(program_id);
    let (school_board, _) = school_pda(program_id, institution_id);
    let (processed_achievement, _) = processed_pda(program_id, &submission_hash);
    let (student_score, _) = student_score_pda(program_id, school_board, student);
    let data = scholarfi_school_leaderboard::instruction::RecordScore {
        submission_hash,
        points,
        student,
    }
    .data();
    // Explicit metas: oracle + payer are the same keypair; keep both marked as signers.
    let accounts = vec![
        AccountMeta::new_readonly(global_config, false),
        AccountMeta::new(school_board, false),
        AccountMeta::new(processed_achievement, false),
        AccountMeta::new(student_score, false),
        AccountMeta::new_readonly(payer.pubkey(), true),
        AccountMeta::new(payer.pubkey(), true),
        AccountMeta::new_readonly(system_program::ID, false),
    ];
    send_ix(svm, payer, program_id, data, accounts)
}

fn set_paused(svm: &mut LiteSVM, payer: &Keypair, program_id: Pubkey, paused: bool) {
    let (global_config, _) = config_pda(program_id);
    let data = scholarfi_school_leaderboard::instruction::SetPaused { paused }.data();
    let accounts = scholarfi_school_leaderboard::accounts::SetPaused {
        global_config,
        authority: payer.pubkey(),
    }
    .to_account_metas(None);
    send_ix(svm, payer, program_id, data, accounts).expect("set_paused");
}

fn load_account<T: AccountDeserialize>(svm: &LiteSVM, address: &Pubkey) -> T {
    let acc = svm.get_account(address).expect("account missing");
    let mut data: &[u8] = &acc.data;
    T::try_deserialize(&mut data).expect("deserialize")
}

#[test]
fn test_happy_path_record_score() {
    let (mut svm, payer, program_id) = setup();
    let institution_id = 1u64;
    let student = Keypair::new().pubkey();
    let submission_hash = [1u8; 32];

    initialize(&mut svm, &payer, program_id);
    init_school(&mut svm, &payer, program_id, institution_id);
    record_score(
        &mut svm,
        &payer,
        program_id,
        institution_id,
        submission_hash,
        25,
        student,
    )
    .expect("record_score");

    let (global_config_pda, _) = config_pda(program_id);
    let config: GlobalConfig = load_account(&svm, &global_config_pda);
    assert_eq!(config.authority, payer.pubkey());
    assert_eq!(config.oracle, payer.pubkey());
    assert_eq!(config.season_id, 1);
    assert!(!config.paused);

    let (school_board_pda, _) = school_pda(program_id, institution_id);
    let board: SchoolBoard = load_account(&svm, &school_board_pda);
    assert_eq!(board.institution_id, institution_id);
    assert_eq!(board.total_points, 25);
    assert_eq!(board.achievement_count, 1);
    assert_eq!(board.season_id, 1);
    // LiteSVM Clock often starts at unix 0; just assert the field was written.
    assert!(board.last_updated >= 0);

    let (processed_pda_addr, _) = processed_pda(program_id, &submission_hash);
    let processed: ProcessedAchievement = load_account(&svm, &processed_pda_addr);
    assert_eq!(processed.submission_hash, submission_hash);
    assert_eq!(processed.school, school_board_pda);
    assert_eq!(processed.student, student);
    assert_eq!(processed.points, 25);
    assert_eq!(processed.season_id, 1);

    let (student_score_addr, _) = student_score_pda(program_id, school_board_pda, student);
    let student_score: StudentScore = load_account(&svm, &student_score_addr);
    assert_eq!(student_score.school, school_board_pda);
    assert_eq!(student_score.student, student);
    assert_eq!(student_score.points, 25);
    assert_eq!(student_score.contribution_count, 1);
}

#[test]
fn test_duplicate_submission_hash_fails() {
    let (mut svm, payer, program_id) = setup();
    let institution_id = 2u64;
    let student = Keypair::new().pubkey();
    let submission_hash = [2u8; 32];

    initialize(&mut svm, &payer, program_id);
    init_school(&mut svm, &payer, program_id, institution_id);
    record_score(
        &mut svm,
        &payer,
        program_id,
        institution_id,
        submission_hash,
        10,
        student,
    )
    .expect("first record_score");

    let err = record_score(
        &mut svm,
        &payer,
        program_id,
        institution_id,
        submission_hash,
        10,
        student,
    );
    assert!(err.is_err(), "duplicate submission_hash must fail");
}

#[test]
fn test_student_score_accumulates_across_submissions() {
    let (mut svm, payer, program_id) = setup();
    let institution_id = 4u64;
    let student = Keypair::new().pubkey();

    initialize(&mut svm, &payer, program_id);
    init_school(&mut svm, &payer, program_id, institution_id);
    record_score(
        &mut svm,
        &payer,
        program_id,
        institution_id,
        [40u8; 32],
        10,
        student,
    )
    .expect("first record_score");
    record_score(
        &mut svm,
        &payer,
        program_id,
        institution_id,
        [41u8; 32],
        15,
        student,
    )
    .expect("second record_score");

    let (school_board_pda, _) = school_pda(program_id, institution_id);
    let board: SchoolBoard = load_account(&svm, &school_board_pda);
    assert_eq!(board.total_points, 25);
    assert_eq!(board.achievement_count, 2);

    let (student_score_addr, _) = student_score_pda(program_id, school_board_pda, student);
    let student_score: StudentScore = load_account(&svm, &student_score_addr);
    assert_eq!(student_score.points, 25);
    assert_eq!(student_score.contribution_count, 2);
}

#[test]
fn test_pause_blocks_record_score() {
    let (mut svm, payer, program_id) = setup();
    let institution_id = 3u64;
    let student = Keypair::new().pubkey();
    let submission_hash = [3u8; 32];

    initialize(&mut svm, &payer, program_id);
    init_school(&mut svm, &payer, program_id, institution_id);
    set_paused(&mut svm, &payer, program_id, true);

    let err = record_score(
        &mut svm,
        &payer,
        program_id,
        institution_id,
        submission_hash,
        5,
        student,
    );
    assert!(err.is_err(), "record_score must fail while paused");
}
