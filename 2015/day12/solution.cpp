// Day 12: tiny recursive-descent JSON scanner returning (sum of all numbers, sum ignoring objects with a "red" value).
#include <cctype>
#include <fstream>
#include <iostream>
#include <iterator>
#include <string>

struct Val {
    long all = 0, nored = 0;
    bool is_red = false;
};

struct Parser {
    std::string b;
    size_t i = 0;

    void ws() { while (i < b.size() && isspace((unsigned char)b[i])) i++; }

    std::string str() {
        i++;  // opening quote
        size_t start = i;
        while (b[i] != '"') i += b[i] == '\\' ? 2 : 1;
        std::string s = b.substr(start, i - start);
        i++;
        return s;
    }

    Val value() {
        ws();
        Val v;
        if (b[i] == '"') {
            v.is_red = str() == "red";
        } else if (b[i] == '[' || b[i] == '{') {
            char open = b[i], close = open == '[' ? ']' : '}';
            bool red = false;
            i++;
            for (;;) {
                ws();
                if (b[i] == close) { i++; break; }
                if (b[i] == ',') { i++; continue; }
                if (open == '{') { str(); ws(); i++; }  // key and colon
                Val e = value();
                v.all += e.all;
                v.nored += e.nored;
                red |= e.is_red;
            }
            if (open == '{' && red) v.nored = 0;
        } else {
            size_t start = i;
            while (i < b.size() && (b[i] == '-' || isdigit((unsigned char)b[i]))) i++;
            v.all = v.nored = std::stol(b.substr(start, i - start));
        }
        return v;
    }
};

int main(int argc, char** argv) {
    std::ifstream f(argc > 1 ? argv[1] : "input.txt");
    Parser p;
    p.b.assign(std::istreambuf_iterator<char>(f), std::istreambuf_iterator<char>());
    Val v = p.value();
    std::cout << v.all << "\n" << v.nored << "\n";
}
