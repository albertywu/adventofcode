// Per column, the most common letter (part 1) and least common letter (part 2).
#include <bits/stdc++.h>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<string> lines;
    string s;
    while (in >> s) lines.push_back(s);
    string p1, p2;
    for (size_t c = 0; c < lines[0].size(); c++) {
        int cnt[256] = {0};
        for (auto& l : lines) cnt[(unsigned char)l[c]]++;
        int hi = -1, lo = -1;
        for (int ch = 0; ch < 256; ch++) {
            if (!cnt[ch]) continue;
            if (hi < 0 || cnt[ch] > cnt[hi]) hi = ch;
            if (lo < 0 || cnt[ch] < cnt[lo]) lo = ch;
        }
        p1 += (char)hi;
        p2 += (char)lo;
    }
    printf("%s\n%s\n", p1.c_str(), p2.c_str());
}
