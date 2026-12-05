// Part 1: count ids with a letter appearing exactly 2x / 3x. Part 2: find the pair differing in one position.
#include <fstream>
#include <iostream>
#include <string>
#include <vector>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<string> ids;
    string s;
    while (in >> s) ids.push_back(s);
    int c2 = 0, c3 = 0;
    for (auto& id : ids) {
        int cnt[256] = {0};
        for (unsigned char ch : id) cnt[ch]++;
        bool h2 = false, h3 = false;
        for (int v : cnt) { h2 |= v == 2; h3 |= v == 3; }
        c2 += h2;
        c3 += h3;
    }
    cout << c2 * c3 << "\n";
    for (size_t i = 0; i < ids.size(); i++)
        for (size_t j = i + 1; j < ids.size(); j++) {
            const string &a = ids[i], &b = ids[j];
            int diff = -1, n = 0;
            for (size_t k = 0; k < a.size() && n < 2; k++)
                if (a[k] != b[k]) { n++; diff = k; }
            if (n == 1) { cout << a.substr(0, diff) + a.substr(diff + 1) << "\n"; return 0; }
        }
}
