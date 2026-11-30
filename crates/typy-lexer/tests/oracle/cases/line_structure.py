"""Line structure: logical lines, joining, blank lines and indentation (LR 2.1)."""

total = 1 + \
    2 + \
        3
months = ['January', 'February',   # a comment inside brackets
          'March',

          'April']    # a blank line inside brackets above
x = 1; y = 2; z = (x
    + y)


if total:
	indented_with_a_tab = True
	if months:
	    mixed_consistently = True
	    if x:
	        deeper = 1
	# a comment at a lower indentation changes no block
	        # nor at a higher one
	back_to_the_tab = 2
if x:
        eight = 8
        if y:
                sixteen = 16
for _ in (): pass
while False: break
   
# a line of spaces above ends nothing
def blocks():
    if x:
        if y:
            return 1
    return 2
