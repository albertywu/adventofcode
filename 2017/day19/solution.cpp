// Walk the path: go straight, at '+' turn to the perpendicular side that has track; collect letters and count steps.
#include <cctype>
#include <fstream>
#include <iostream>
#include <string>
#include <vector>
using namespace std;

vector<string> grid;

char at(int r, int c) {
    if (r >= 0 && r < (int)grid.size() && c >= 0 && c < (int)grid[r].size()) return grid[r][c];
    return ' ';
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string line;
    while (getline(in, line)) grid.push_back(line);
    while (!grid.empty() && grid.back().find_first_not_of(' ') == string::npos) grid.pop_back();
    int r = 0, c = grid[0].find('|');
    int dr = 1, dc = 0;
    string letters;
    int steps = 0;
    while (at(r, c) != ' ') {
        char ch = at(r, c);
        if (isalpha((unsigned char)ch)) letters += ch;
        else if (ch == '+') {
            int cand[2][2] = {{dc, dr}, {-dc, -dr}};
            for (auto& d : cand)
                if (at(r + d[0], c + d[1]) != ' ') { dr = d[0]; dc = d[1]; break; }
        }
        steps++;
        r += dr; c += dc;
    }
    cout << letters << "\n" << steps << "\n";
}
