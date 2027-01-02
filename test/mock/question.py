"""A question of the app to a wiki, as api.php gets it."""


# The app puts its name behind every summary. The tests look at what comes before it; where a page is saved, below, the name has to be there.
def unnamed(summary):
    return "" if summary == "via WikiManitas" else summary.removesuffix(" via WikiManitas")


class Question(dict):
    """The parameters of a question. question("titles") is one of them, or an empty text if the app did not send it."""

    def __call__(self, name):
        return unnamed(self.get(name, ""))
