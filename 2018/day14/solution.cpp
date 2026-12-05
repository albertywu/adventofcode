// Simulate the two elves on a digit scoreboard (vector<uint8_t>).
// Part 1: ten scores after N recipes; part 2: index where the digits of N first appear.
#include <fstream>
#include <iostream>
#include <string>
#include <vector>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string s;
    in >> s;
    size_t n = stoul(s), tl = s.size();
    vector<int> target;
    for (char ch : s) target.push_back(ch - '0');
    vector<int> board = {3, 7};
    size_t a = 0, b = 1;
    string p1;
    long p2 = -1;
    auto check = [&]() {
        if (p2 >= 0 || board.size() < tl) return;
        for (size_t i = 0; i < tl; i++)
            if (board[board.size() - tl + i] != target[i]) return;
        p2 = board.size() - tl;
    };
    while (p2 < 0) {
        int t = board[a] + board[b];
        if (t >= 10) { board.push_back(1); check(); }
        board.push_back(t % 10);
        check();
        a = (a + 1 + board[a]) % board.size();
        b = (b + 1 + board[b]) % board.size();
        if (p1.empty() && board.size() >= n + 10)
            for (size_t i = n; i < n + 10; i++) p1 += char('0' + board[i]);
    }
    cout << p1 << "\n" << p2 << "\n";
}
