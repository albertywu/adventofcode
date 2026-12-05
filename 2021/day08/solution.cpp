// Part 1: count outputs of length 2,3,4,7 (digits 1,7,4,8). Part 2: a digit is identified by the sum, over its
// segments, of how often each segment appears among the 10 patterns (this score is unique per digit).
#include <fstream>
#include <iostream>
#include <map>
#include <sstream>
#include <string>
#include <vector>
using namespace std;

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    vector<string> stdd = {"abcefg", "cf", "acdeg", "acdfg", "bcdf", "abdfg", "abdefg", "acf", "abcdefg", "abcdfg"};
    int stdFreq[7] = {};
    for (auto& s : stdd)
        for (char c : s) stdFreq[c - 'a']++;
    map<int, int> score;
    for (int d = 0; d < 10; d++) {
        int t = 0;
        for (char c : stdd[d]) t += stdFreq[c - 'a'];
        score[t] = d;
    }
    long long p1 = 0, p2 = 0;
    string line;
    while (getline(f, line)) {
        size_t bar = line.find('|');
        if (bar == string::npos) continue;
        istringstream a(line.substr(0, bar)), b(line.substr(bar + 1));
        int freq[7] = {};
        string w;
        while (a >> w)
            for (char c : w) freq[c - 'a']++;
        long long v = 0;
        while (b >> w) {
            if (w.size() == 2 || w.size() == 3 || w.size() == 4 || w.size() == 7) p1++;
            int t = 0;
            for (char c : w) t += freq[c - 'a'];
            v = v * 10 + score[t];
        }
        p2 += v;
    }
    cout << p1 << "\n" << p2 << "\n";
}
