// Simulate moves on two keypad layouts; a move onto a blank cell is ignored.
#include <bits/stdc++.h>
using namespace std;

string code(const vector<string>& pad, const vector<string>& lines) {
    int r = 0, c = 0;
    for (int i = 0; i < (int)pad.size(); i++)
        if (pad[i].find('5') != string::npos) { r = i; c = pad[i].find('5'); }
    string out;
    for (auto& ln : lines) {
        for (char ch : ln) {
            int nr = r, nc = c;
            if (ch == 'U') nr--; else if (ch == 'D') nr++; else if (ch == 'L') nc--; else nc++;
            if (nr >= 0 && nr < (int)pad.size() && nc >= 0 && nc < (int)pad[nr].size() && pad[nr][nc] != ' ') { r = nr; c = nc; }
        }
        out += pad[r][c];
    }
    return out;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    vector<string> lines;
    string s;
    while (in >> s) lines.push_back(s);
    printf("%s\n", code({"123", "456", "789"}, lines).c_str());
    printf("%s\n", code({"  1  ", " 234 ", "56789", " ABC ", "  D  "}, lines).c_str());
}
