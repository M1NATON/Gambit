# Your first game

1. On first launch select **English**, then **Back to board**. Open **New game**, choose **Computer → Adaptive**, select **White** and start. Adaptive begins at Casual for a new player.
2. Click the pawn on e2 and then e4. Dots show legal moves. The pawn controls d5 and f5 and frees your bishop and queen. Wait for Black’s reply.
3. Before moving again, ask what Black threatens. Press **H** for an idea. Press it again for **Show move**. Try to explain the move before playing it.
4. After a mistake, compare the move you played with the coach’s line. Step forward until you see what changed. Which piece is now attacked or undefended? Use **Undo** to retry.
5. For castling, select the king and then its destination or rook. The king and rook must retain castling rights, the path must be clear and the king cannot start, pass or finish in check.

## Playing without coaching

Choose **New game → Computer → No coach**. During a game, click the level beside Stockfish, select **No coach** and click **Apply**. The choice is saved with the game. This hides coaching, arrows, scores and the evaluation bar, disables H and skips mistake pauses. Review and the game summary are still available on request. The engine continues to calculate in the background for the opponent, adaptive play and statistics. A move made before the calculation finishes may have no score.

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

The coach card scores moves from the mover’s perspective. When available, it compares moves from the same search at equal depth. Moves within 0.10 pawns of the top score can share the best grade. This tolerance does not apply to mate or tablebase scores. If your move was outside the candidate lines, the coach uses the evaluation after it. Casual and Advanced select from evaluated lines. The coach distinguishes the actual reply from the engine’s top choice.

## Strength and endings

Choose **New game → By Elo** or click the current level beside Stockfish. Single arrows move one step, double arrows move five. From 1320 to 3190, the opponent uses Stockfish’s native Elo setting. Lower presets (400–1200) simulate errors and are marked ≈. Actual playing strength depends on hardware and search time. The coach always evaluates independently.

Under **Settings → Engine**, choose 1–16 threads (up to your available processors), 16–512 MiB of hash memory, a time budget (150–5000 ms) and a depth cap (6–30 plies). The first limit reached ends each search. In native Elo mode the computer runs an additional search for its reply. Apply saves the settings and restarts analysis of the current unfinished game. For defaults, choose Reset then Apply.

**Settings → Updates** checks the latest stable GitHub release on startup unless disabled. Select Download and then Open installer. Close Gambit to complete installation. The app verifies the size and SHA-256 reported by GitHub. On Linux, xdg-open uses your default package handler. Updates are stored under the updates subfolder of your data directory.

The bot uses the same Stockfish 19 engine at every level. Beginner, Casual and Advanced allow progressively fewer weak moves. By default, Master takes the first line and gets 740 ms instead of 320 ms. Puzzles use 120 ms. Two CPU threads, 64 MiB of hash and three candidate lines keep analysis lightweight. The app estimates a training range from unassisted decisions. Hints, retries and forced moves are excluded.

With Auto time, the first hint in a position gives Stockfish up to two seconds at every opponent level. Manual time and depth limits still apply. The coach reuses a search that already had the same time budget and uses Syzygy for covered endings. It checks for mate threats, checks, exchanges and double attacks. **Show move** reveals the arrow and a sample continuation when available. In **6…Nxe4 7.Nxe4 Qd4**, Black moves first. Your opponent may choose a different reply.

**Hint → Show move → Explore the plan** opens a sample line when a reply is available during regular play. See up to three moves for your side, each with a short explanation. Select a step to see the position or use ← and → to follow both sides. Press **Esc** to return to the hint. Exploring a line leaves the game unchanged.

After a mistake, select **Why is another move better?** The left tab shows your move and the right tab shows the coach’s line. Read **What changes** and play through both lines. For instance, after **6…Nxe4 7.Nxe4 Qd4** the queen attacks the knights on e4 and e5. If White castles, **8…Qxe5** wins back a piece.

**½ Draw** opens a proposal. A half-move is a turn by either side. A pawn move or capture resets the 100-half-move counter. The app ends games automatically on stalemate, insufficient material, threefold repetition and the 50-move limit. A drawn tablebase position still requires accurate play. Syzygy covers three or four pieces including kings without castling rights. Outside the tables, the bot looks for at least 40 half-moves, six scores within ±0.25 and eight half-moves without a pawn move or capture.

## Shortcuts and backup

**H** hint · **F** flip · **Ctrl+Z** undo · **Ctrl+N** new game · **Ctrl+← / →** review · **Esc** close. With the board focused, use arrows and Enter to move.

Close Gambit before copying the folder containing `games.json` and `profiles.json`.

- Windows — `%LOCALAPPDATA%\GambitChess`
- macOS — `~/Library/Application Support/GambitChess`
- Linux — `$XDG_DATA_HOME/GambitChess` or `~/.local/share/GambitChess`
