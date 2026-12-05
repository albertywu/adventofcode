// Marble game on a circular doubly linked list stored in vectors; part 2 is 100x more marbles.
#include <algorithm>
#include <fstream>
#include <iostream>
#include <vector>
using namespace std;

long long play(int players, int last) {
    vector<int> next(last + 1, 0), prev(last + 1, 0);
    vector<long long> scores(players, 0);
    int cur = 0;
    for (int m = 1; m <= last; m++) {
        if (m % 23 == 0) {
            for (int k = 0; k < 7; k++) cur = prev[cur];
            scores[m % players] += m + cur;
            int p = prev[cur], n = next[cur];
            next[p] = n;
            prev[n] = p;
            cur = n;
        } else {
            int a = next[cur], b = next[a];
            next[a] = m; prev[m] = a;
            next[m] = b; prev[b] = m;
            cur = m;
        }
    }
    return *max_element(scores.begin(), scores.end());
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string s((istreambuf_iterator<char>(in)), istreambuf_iterator<char>());
    vector<int> n;
    for (size_t i = 0; i < s.size();) {
        if (isdigit((unsigned char)s[i])) {
            size_t j = i;
            while (j < s.size() && isdigit((unsigned char)s[j])) j++;
            n.push_back(stoi(s.substr(i, j - i)));
            i = j;
        } else i++;
    }
    cout << play(n[0], n[1]) << "\n" << play(n[0], n[1] * 100) << "\n";
}
