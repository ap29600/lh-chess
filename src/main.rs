mod board;
mod treesearch;


fn main() {
    let human_player = |mut b: board::Board, color: board::Color| {
        let mut input = String::new();
        let moves = match color {
            board::Color::White => b.moves(),
            board::Color::Black => {
                b.flip_player();
                let mut moves = b.moves();
                for mov in &mut moves {
                    mov.flip_player()
                }
                moves
            }
        };
        for (i, mov) in moves.iter().enumerate() {
            print!(" {i:2}: {mov} |");
            if i % 10 == 9 {
                println!()
            };
        }
        println!();
        input.clear();
        std::io::stdin().read_line(&mut input).expect("couldn't read from stdin");
        let mov = moves[input.trim().parse::<usize>().expect("couldn't parse input number")];
        println!("{mov}");
        mov
    };

    let computer_player = |mut b: board::Board, color: board::Color| {
        if color == board::Color::Black {
            b.flip_player();
        };
        let mut tree = treesearch::TreeSearchData::from_position(b);
        tree.think(std::time::Duration::from_millis(10000));
        let mut mov = tree.extract_move().unwrap();
        if color == board::Color::Black {
            mov.flip_player();
        }
        tree.report();
        println!("{mov}");
        mov
    };

    let mut board = board::Board::default();

    loop {
        match board.game_status() {
            board::GameStatus::CheckMate => { println!("player 2 wins by checkmate"); break; },
            board::GameStatus::StaleMate => { println!("draw by stalemate"); break; },
            board::GameStatus::Ongoing => (),
        }
        println!("{board}");
        board.apply_move(human_player(board, board::Color::White));
        board.flip_player();
        let status = board.game_status();
        board.flip_player();
        match status {
            board::GameStatus::CheckMate => { println!("player 1 wins by checkmate"); break; },
            board::GameStatus::StaleMate => { println!("draw by stalemate"); break; },
            board::GameStatus::Ongoing => (),
        }
        println!("{board}");
        board.apply_move(computer_player(board, board::Color::Black));

    }
    println!("Final position");
    println!("{board}");
}
