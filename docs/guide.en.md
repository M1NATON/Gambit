# Your first game

1. On first launch select **English**, then **Back to board**. Open **New game**, choose **Computer → Adaptive**, select **White** and start. Adaptive begins at Casual for a new player.
2. Click the pawn on e2 and then e4. Dots show legal moves. The pawn controls d5 and f5 and frees your bishop and queen. Wait for Black’s reply.
3. Before moving again, ask what Black threatens. Press **H** for an idea. Press it again for **Show move**. Try to explain the move before playing it.
4. After a mistake, compare the move you played with the coach’s line. Step forward until you see what changed. Which piece is now attacked or undefended? Use **Undo** to retry.
5. For castling, select the king and then its destination or rook. The king and rook must retain castling rights, the path must be clear and the king cannot start, pass or finish in check.

## Around the board

| Control | What it does |
| --- | --- |
| Level beside Stockfish | Change difficulty without starting over. Adaptive rechecks up to six recent decisions every three independent moves. |
| Coach or profile avatar | Set names and local profile photos. Use PNG, JPG or WebP up to 25 MB and 40 MP. |
| Moves / Scores | Revisit a position or see move quality. Positive scores favor White. A pawn is about one unit. M indicates mate. |
| Review | Explore engine lines. Use **Play from here** to branch. Copy PGN above the move list. |
| History | Reopen a saved game. |
| Statistics | Filter computer games by color, review mistakes and track progress. |
| Puzzles | Find mate in one. |
| Settings | Change language, colors, animation, legal move dots and evaluation. Reopen **Getting started**. |

## Strength and endings

The bot uses the same Stockfish 19 engine at every level. Beginner, Casual and Advanced allow progressively fewer weak moves. Master takes the first line and gets 740 ms instead of 320 ms. Puzzles use 120 ms. Two CPU threads, 64 MiB of hash and three candidate lines keep analysis lightweight. The app estimates a training range from unassisted decisions. Hints, retries and forced moves are excluded.

**½ Draw** opens a proposal. A half-move is a turn by either side. A pawn move or capture resets the 100-half-move counter. The app ends games automatically on stalemate, insufficient material, threefold repetition and the 50-move limit. A drawn tablebase position still requires accurate play. Syzygy covers three or four pieces including kings without castling rights. Outside the tables, the bot looks for at least 40 half-moves, six scores within ±0.25 and eight half-moves without a pawn move or capture.

## Shortcuts and backup

**H** hint · **F** flip · **Ctrl+Z** undo · **Ctrl+N** new game · **Ctrl+← / →** review · **Esc** close. With the board focused, use arrows and Enter to move.

Close Gambit before copying the folder containing `games.json` and `profiles.json`.

- Windows — `%LOCALAPPDATA%\GambitChess`
- macOS — `~/Library/Application Support/GambitChess`
- Linux — `$XDG_DATA_HOME/GambitChess` or `~/.local/share/GambitChess`
