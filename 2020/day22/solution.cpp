// Crab Combat with deques; part 2 is Recursive Combat with per-game seen-state set (repeat => player 1 wins).
#include <bits/stdc++.h>
using namespace std;
typedef deque<int> Deck;
long long score(const Deck& d) {
    long long s = 0;
    for (size_t i = 0; i < d.size(); i++) s += (long long)d[i] * (d.size() - i);
    return s;
}
pair<int, Deck> play(Deck p1, Deck p2, bool recursive) {
    set<pair<Deck, Deck>> seen;
    while (!p1.empty() && !p2.empty()) {
        if (recursive && !seen.insert({p1, p2}).second) return {1, p1};
        int x = p1.front(), y = p2.front();
        p1.pop_front();
        p2.pop_front();
        bool p1wins;
        if (recursive && (int)p1.size() >= x && (int)p2.size() >= y)
            p1wins = play(Deck(p1.begin(), p1.begin() + x), Deck(p2.begin(), p2.begin() + y), true).first == 1;
        else
            p1wins = x > y;
        if (p1wins) p1.push_back(x), p1.push_back(y);
        else p2.push_back(y), p2.push_back(x);
    }
    return p1.empty() ? make_pair(2, p2) : make_pair(1, p1);
}
int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    Deck d[2];
    string line;
    int k = -1;
    while (getline(in, line)) {
        if (line.rfind("Player", 0) == 0) k++;
        else if (!line.empty()) d[k].push_back(stoi(line));
    }
    printf("%lld\n", score(play(d[0], d[1], false).second));
    printf("%lld\n", score(play(d[0], d[1], true).second));
}
