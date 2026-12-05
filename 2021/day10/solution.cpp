// Stack-match brackets. A mismatched closer scores for part 1; lines that just run out leave a stack whose
// completion string is scored base-5 for part 2 (answer = median).
#include <algorithm>
#include <fstream>
#include <iostream>
#include <map>
#include <string>
#include <vector>
using namespace std;

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    map<char, char> pairs = {{'(', ')'}, {'[', ']'}, {'{', '}'}, {'<', '>'}};
    map<char, long long> err = {{')', 3}, {']', 57}, {'}', 1197}, {'>', 25137}};
    map<char, long long> fix = {{')', 1}, {']', 2}, {'}', 3}, {'>', 4}};
    long long p1 = 0;
    vector<long long> scores;
    string line;
    while (f >> line) {
        string stack;
        bool corrupt = false;
        for (char ch : line) {
            if (pairs.count(ch)) {
                stack += pairs[ch];
                continue;
            }
            char top = stack.back();
            stack.pop_back();
            if (top != ch) {
                p1 += err[ch];
                corrupt = true;
                break;
            }
        }
        if (!corrupt) {
            long long s = 0;
            for (auto it = stack.rbegin(); it != stack.rend(); ++it) s = s * 5 + fix[*it];
            scores.push_back(s);
        }
    }
    sort(scores.begin(), scores.end());
    cout << p1 << "\n" << scores[scores.size() / 2] << "\n";
}
