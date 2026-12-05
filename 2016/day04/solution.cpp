// Validate rooms by letter-frequency checksum; part 2 rotates names by the sector ID and finds the northpole room.
#include <bits/stdc++.h>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    long total = 0, north = -1;
    while (getline(in, line)) {
        if (line.find_first_not_of(" \r\n") == string::npos) continue;
        size_t d = line.rfind('-'), b = line.find('[');
        string body = line.substr(0, d);
        int sector = stoi(line.substr(d + 1, b - d - 1));
        string check = line.substr(b + 1, line.find(']') - b - 1);
        int cnt[26] = {0};
        for (char ch : body) if (ch != '-') cnt[ch - 'a']++;
        vector<int> letters;
        for (int i = 0; i < 26; i++) if (cnt[i]) letters.push_back(i);
        sort(letters.begin(), letters.end(), [&](int a, int c) { return cnt[a] != cnt[c] ? cnt[a] > cnt[c] : a < c; });
        string top;
        for (size_t i = 0; i < letters.size() && i < 5; i++) top += char('a' + letters[i]);
        if (top != check) continue;
        total += sector;
        string name = body;
        for (char& ch : name) ch = ch == '-' ? ' ' : char((ch - 'a' + sector) % 26 + 'a');
        if (name.find("northpole") != string::npos) north = sector;
    }
    printf("%ld\n%ld\n", total, north);
}
