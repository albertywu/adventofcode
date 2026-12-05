// Day 1: first/last digit per line; part 2 also accepts spelled-out digits (overlaps allowed).
#include <bits/stdc++.h>
using namespace std;

static const vector<string> W = {"one", "two", "three", "four", "five", "six", "seven", "eight", "nine"};

int val(const string& line, bool words) {
    vector<int> ds;
    for (size_t i = 0; i < line.size(); i++) {
        if (isdigit((unsigned char)line[i])) ds.push_back(line[i] - '0');
        else if (words)
            for (size_t k = 0; k < W.size(); k++)
                if (line.compare(i, W[k].size(), W[k]) == 0) ds.push_back(k + 1);
    }
    return ds.empty() ? 0 : ds.front() * 10 + ds.back();
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string l;
    long a = 0, b = 0;
    while (in >> l) { a += val(l, false); b += val(l, true); }
    printf("%ld\n%ld\n", a, b);
}
