// Greedy: pick the largest possible subsequence of k digits (2 for part 1, 12 for part 2) per bank.
#include <bits/stdc++.h>
using namespace std;

long long best(const string& line, int k) {
    long long out = 0;
    size_t start = 0;
    for (int i = 0; i < k; i++) {
        size_t end = line.size() - (k - i - 1), bi = start;
        for (size_t j = start; j < end; j++)
            if (line[j] > line[bi]) bi = j;
        out = out * 10 + (line[bi] - '0');
        start = bi + 1;
    }
    return out;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<string> lines;
    string l;
    while (in >> l) lines.push_back(l);
    for (int k : {2, 12}) {
        long long sum = 0;
        for (auto& s : lines) sum += best(s, k);
        printf("%lld\n", sum);
    }
}
