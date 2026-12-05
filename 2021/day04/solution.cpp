// Simulate bingo: draw numbers, mark boards, record each board's win in order. Score = sum of unmarked * last draw.
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
using namespace std;

struct Board {
    int v[5][5];
    bool m[5][5] = {};
    bool won = false;
    bool wins() const {
        for (int i = 0; i < 5; i++) {
            bool row = true, col = true;
            for (int j = 0; j < 5; j++) {
                row = row && m[i][j];
                col = col && m[j][i];
            }
            if (row || col) return true;
        }
        return false;
    }
};

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    string line;
    getline(f, line);
    vector<int> draws;
    stringstream ss(line);
    string tok;
    while (getline(ss, tok, ',')) draws.push_back(stoi(tok));
    vector<Board> boards;
    int x;
    while (f >> x) {
        Board b;
        b.v[0][0] = x;
        for (int i = 1; i < 25; i++) f >> b.v[i / 5][i % 5];
        boards.push_back(b);
    }
    vector<int> scores;
    for (int d : draws) {
        for (auto& b : boards) {
            if (b.won) continue;
            for (int r = 0; r < 5; r++)
                for (int c = 0; c < 5; c++)
                    if (b.v[r][c] == d) b.m[r][c] = true;
            if (b.wins()) {
                b.won = true;
                int s = 0;
                for (int r = 0; r < 5; r++)
                    for (int c = 0; c < 5; c++)
                        if (!b.m[r][c]) s += b.v[r][c];
                scores.push_back(s * d);
            }
        }
    }
    cout << scores.front() << "\n" << scores.back() << "\n";
}
