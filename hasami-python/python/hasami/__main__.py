"""python -m hasami dict で配布辞書を管理する。"""

import sys

from .hasami import _cli

if __name__ == "__main__":
    sys.exit(_cli(sys.argv))
